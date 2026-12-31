//! Owner-only receipts and resumable session URLs never enter project backups.
use crate::{Publication, Result, digest, io, owner};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    env,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub(crate) fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(|_| {
            format!(
                "Invalid {}. Check its contents before continuing.",
                path.display()
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io(e)),
    }
}

pub(crate) fn write(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut f = NamedTempFile::new_in(path.parent().ok_or("Missing parent")?).map_err(io)?;
    serde_json::to_writer_pretty(&mut f, value).map_err(|e| e.to_string())?;
    f.write_all(b"\n").map_err(io)?;
    f.as_file().sync_all().map_err(io)?;
    f.persist(path).map_err(|e| io(e.error))?;
    Ok(())
}

pub(crate) struct Store {
    pub credentials: PathBuf,
    pub root: PathBuf,
    pub project: PathBuf,
    pub key: String,
}

impl Store {
    pub fn new(dir: &Path) -> Result<Self> {
        owner()?;
        let project = dir.canonicalize().map_err(io)?;
        let var = |name: &str| {
            env::var_os(name)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
        };
        let creds = var("VIDNI_YOUTUBE")
            .or_else(|| {
                var("VIDNI_CONFIG")
                    .or_else(|| {
                        var("XDG_CONFIG_HOME")
                            .or_else(|| var("HOME").map(|p| p.join(".config")))
                            .map(|p| p.join("vidni"))
                    })
                    .map(|p| p.join("youtube.json"))
            })
            .ok_or("Set VIDNI_YOUTUBE to a private file outside the project")?;
        let creds = std::path::absolute(creds).map_err(io)?;
        let parent = creds.parent().ok_or("Missing credentials directory")?;
        let parent = if parent.exists() {
            parent.canonicalize().map_err(io)?
        } else {
            parent.to_owned()
        };
        let credentials = parent.join(creds.file_name().ok_or("Missing credentials file name")?);
        let root = parent.join(format!(
            "{}.d",
            credentials.file_name().unwrap().to_string_lossy()
        ));
        let store = Self {
            credentials,
            root,
            key: digest(&project)?,
            project,
        };
        store.check()?;
        Ok(store)
    }
    pub fn check(&self) -> Result<()> {
        let path = &self.credentials;
        if path
            .parent()
            .unwrap()
            .ancestors()
            .any(|p| p.join("vidni.toml").is_file())
            || self.project.join("vidni.toml").is_file() && path.starts_with(&self.project)
        {
            return Err(format!(
                "{} is inside the project: credentials are kept outside it",
                path.display()
            ));
        }
        for file in [path, &self.root, &self.connection()] {
            if let Ok(meta) = file.symlink_metadata() {
                if meta.file_type().is_symlink() {
                    return Err("A YouTube settings file cannot be a symbolic link".into());
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if meta.permissions().mode() & 0o077 != 0 {
                        return Err(format!(
                            "{} can be read by others on this machine. Restrict access to yourself.",
                            file.display()
                        ));
                    }
                }
            }
        }
        Ok(())
    }
    /// Keep the Google download byte-for-byte intact when it is the config file.
    pub fn connection(&self) -> PathBuf {
        self.root.join("connection.json")
    }
    /// Serialize desktop, CLI and course operations, including across crashes.
    pub fn lock(&self) -> Result<File> {
        let mut b = fs::DirBuilder::new();
        b.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            b.mode(0o700);
        }
        b.create(&self.root).map_err(io)?;
        self.check()?;
        let f = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.root.join("operation.lock"))
            .map_err(io)?;
        f.try_lock().map_err(
            |_| "Another Vidni distribution operation is running. Retry when it finishes.",
        )?;
        Ok(f)
    }
    pub fn path(&self, release: &str, kind: &str) -> PathBuf {
        self.root.join(format!(
            "{}-{}.{kind}.json",
            self.key,
            vidni_core::capture::sha256_hex(release.as_bytes())
        ))
    }
    pub fn history(&self) -> Result<Vec<Publication>> {
        let mut items = Vec::new();
        if self.root.is_dir() {
            for entry in fs::read_dir(&self.root).map_err(io)? {
                let p = entry.map_err(io)?.path();
                let name = p.file_name().unwrap().to_string_lossy();
                if name.starts_with(&self.key)
                    && name.ends_with(".job.json")
                    && let Some(job) = read::<crate::delivery::Job>(&p)?
                {
                    items.push(job.told());
                }
            }
        }
        items.sort_by(|a, b| b.updated.cmp(&a.updated));
        Ok(items)
    }
}
