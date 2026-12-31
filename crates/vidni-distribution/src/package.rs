use crate::{
    Publication, Result, account, digest, io,
    store::{self, Store},
    valid_id,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use vidni_core::{
    platforms, publish, ratify,
    release::{self, Record, Voice},
    validate,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Visibility {
    pub privacy: String,
    #[serde(default)]
    pub publish_at: String,
}
impl Default for Visibility {
    fn default() -> Self {
        Self {
            privacy: "private".into(),
            publish_at: String::new(),
        }
    }
}
impl Visibility {
    pub fn check(&self) -> Result<()> {
        if !matches!(self.privacy.as_str(), "private" | "unlisted" | "public") {
            return Err(format!(
                "{} isn't a visibility: private, unlisted or public",
                self.privacy
            ));
        }
        if !self.publish_at.is_empty() {
            let at = OffsetDateTime::parse(&self.publish_at, &Rfc3339)
                .map_err(|_| "Use a future RFC 3339 timestamp with a time zone")?;
            if self.privacy != "private"
                || at <= OffsetDateTime::now_utc() + time::Duration::seconds(60)
            {
                return Err("Schedule a private video more than a minute in the future".into());
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Form {
    pub release: String,
    pub fingerprint: String,
    pub channel: String,
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub playlist: String,
    pub thumbnail: String,
    pub captions: bool,
    pub language: String,
    pub audience: Option<bool>,
    pub altered: bool,
    pub notify: bool,
    pub visibility: Visibility,
}
impl Form {
    pub fn check(&self) -> Result<()> {
        if self.title.trim().is_empty()
            || self.title.chars().count() > 100
            || self.title.contains(['<', '>', '\n', '\r'])
        {
            return Err("Use a title of 1–100 characters without angle brackets".into());
        }
        if self.description.len() > 5000
            || self.description.contains(['<', '>'])
            || self.description.contains("[YouTube link]")
        {
            return Err("Check the description for placeholders, angle brackets or more than 5000 UTF-8 bytes".into());
        }
        if publish::tags_length(&self.tags) > 500
            || self
                .tags
                .iter()
                .any(|s| s.trim().is_empty() || s.contains(['<', '>']))
        {
            return Err("Check the tags (500 characters including separators)".into());
        }
        if self.captions
            && (self.language.is_empty()
                || self.language.len() > 35
                || !self
                    .language
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-'))
        {
            return Err("Choose a caption language, such as en or en-US".into());
        }
        if self.audience.is_none() {
            return Err("Choose whether this video is made for kids".into());
        }
        if !valid_id(&self.channel) {
            return Err("Connect YouTube and review your channel".into());
        }
        self.visibility.check()
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Package {
    pub cut: String,
    pub platform: String,
    pub group: String,
    pub video: String,
    pub sha256: String,
    pub seconds: f64,
    pub thumbnails: BTreeMap<String, String>,
    /// The caption file and its hash; empty for a finished video, which
    /// has none.
    pub subtitle: String,
    pub subtitle_hash: String,
    pub form: Form,
    pub saved: bool,
    pub publication: Option<Publication>,
}
impl Package {
    pub fn folder(&self, dir: &Path) -> PathBuf {
        dir.join("out").join(&self.platform).join(&self.cut)
    }
    pub(crate) fn verify(&self, f: &Form) -> Result<()> {
        if self.form.release != f.release
            || self.form.fingerprint != f.fingerprint
            || self.form.channel != f.channel
        {
            return Err(
                "The channel, release or files changed. Reload and review the current cut.".into(),
            );
        }
        if !f.thumbnail.is_empty() && !self.thumbnails.contains_key(&f.thumbnail) {
            return Err("Select a thumbnail from the current export".into());
        }
        if f.captions && self.subtitle.is_empty() {
            return Err(
                "This release's finished video has no caption file: the cut's captions are timed without what was added. Turn captions off, and add a file in YouTube Studio if you have one."
                    .into(),
            );
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct Facts {
    video: String,
    title: String,
    description: String,
    tags: Vec<String>,
}

/// A publishing companion can supply a better description than the generic
/// export. It cannot select files, permissions, playlists or visibility.
#[derive(Serialize, Deserialize)]
pub struct Companion {
    pub sha256: String,
    pub description: String,
    pub group: String,
}

fn local(dir: &Path, name: &str) -> Result<PathBuf> {
    if !Path::new(name).file_name().is_some_and(|s| s == name) {
        return Err("Invalid export filename".into());
    }
    let path = dir.join(name);
    if path
        .symlink_metadata()
        .is_ok_and(|m| m.file_type().is_symlink())
    {
        return Err("An exported asset cannot be a symbolic link".into());
    }
    Ok(path)
}

// Hash the actual open file in bounded memory, even for long recordings.
pub(crate) fn verified_video(path: &Path, expected: &str, tag: &str) -> Result<fs::File> {
    use sha2::{Digest, Sha256};
    use std::io::{Read, Seek};
    let mut video = fs::File::open(path).map_err(io)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 256 * 1024];
    loop {
        let n = video.read(&mut buffer).map_err(io)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    if hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
        != expected
    {
        return Err(format!(
            "{} isn't the file that was approved as {tag}",
            path.display()
        ));
    }
    video.rewind().map_err(io)?;
    Ok(video)
}

/// Which of YouTube's two platforms a cut is made for. What is wrong with
/// the project or the cut is for [`prepare`] to say.
pub fn platform(dir: &Path, cut: &str) -> &'static str {
    let short = fs::read_to_string(dir.join("vidni.toml"))
        .ok()
        .and_then(|text| validate::check(&text, Some(dir)).ok())
        .and_then(|project| {
            let made_for = project.cuts.iter().find(|c| c.id == cut)?.platforms();
            let has = |id: &str| made_for.iter().any(|p| p == id);
            Some(has("youtube-shorts") && !has("youtube"))
        });
    match short {
        Some(true) => "youtube-shorts",
        _ => "youtube",
    }
}

pub fn prepare(dir: &Path, cut: &str, platform: &str) -> Result<Package> {
    let store = Store::new(dir)?;
    let dir = &store.project;
    if !matches!(platform, "youtube" | "youtube-shorts") {
        return Err(if platforms::get(platform).is_some() {
            format!("vidni uploads to YouTube only; {platform} is uploaded by hand")
        } else {
            format!("there is no platform {platform:?}; `vidni platforms` lists them")
        });
    }
    let project = validate::check(
        &fs::read_to_string(dir.join("vidni.toml")).map_err(io)?,
        Some(dir),
    )
    .map_err(|_| "Check this project with vidni validate")?;
    let selected = project
        .cuts
        .iter()
        .find(|c| c.id == cut)
        .ok_or_else(|| format!("there is no cut {cut:?}"))?;
    if !selected.platforms().iter().any(|p| p == platform) {
        return Err(format!("cut {cut} isn't made for {platform}"));
    }
    let releases = release::read(dir)?;
    let approved = releases.latest(cut).ok_or_else(|| {
        format!("cut {cut} has no release; `vidni approve --cut {cut}` approves a final")
    })?;
    let record = &approved.build;
    if record.voice != Voice::Takes
        || record.cut != cut
        || !record.problems().is_empty()
        || Record::read(dir, Voice::Takes, cut)?.as_ref() != Some(record)
        || !matches!(
            release::standing(&project, dir, &releases, selected),
            release::Standing::Current(_)
        )
    {
        return Err(
            "The final recording changed or failed QA. Rebuild and approve this cut.".into(),
        );
    }
    let refused = release::refusals(&project, dir, &ratify::read_lock(dir)?, selected);
    if !refused.is_empty() {
        return Err(refused.join("\n"));
    }
    let build = dir.join(Voice::Takes.dir());
    let facts: Facts = store::read(&build.join(format!("{cut}.upload.{platform}.json")))?
        .ok_or("Run vidni final to prepare the YouTube export")?;
    let out = dir.join("out");
    let folder = out.join(platform).join(cut);
    let language = project.for_cut(selected).meta.language.clone();
    // What is uploaded: the release's finished video when it has one, with
    // no caption file, or the build's own with its captions.
    let (sha256, seconds, subtitle, subtitle_hash) = match &approved.finished {
        Some(finished) if finished.file == facts.video => (
            finished.sha256.clone(),
            finished.seconds,
            String::new(),
            String::new(),
        ),
        Some(_) => {
            return Err(
                "The YouTube export isn't of the finished video. Run vidni final to export it again."
                    .into(),
            );
        }
        None => {
            let output = record
                .outputs
                .get(&facts.video)
                .ok_or("The exported video isn't approved")?;
            let fps = record.tools.engine["fps"].as_f64().unwrap_or(30.0);
            let subtitle = format!("{cut}.{language}.srt");
            if release::file_hash(&local(&out, &subtitle)?)? != record.t1.srt {
                return Err("The caption file changed after approval".into());
            }
            (
                output.mp4.clone(),
                output.frame_count as f64 / fps,
                subtitle,
                record.t1.srt.clone(),
            )
        }
    };
    let video = local(&folder, &facts.video)?;
    verified_video(&video, &sha256, &approved.tag)?;
    let mut thumbnails = BTreeMap::new();
    for file in fs::read_dir(&folder).map_err(io)? {
        let name = file.map_err(io)?.file_name().to_string_lossy().into_owned();
        if name == "cover.png" || (name.starts_with("thumbnail-") && name.ends_with(".png")) {
            let image = local(&folder, &name)?;
            if fs::metadata(&image).map_err(io)?.len() <= 50 * 1024 * 1024 {
                thumbnails.insert(name, release::file_hash(&image)?);
            }
        }
    }
    let account = account(dir)?;
    let channel = account.channel.map(|ch| ch.id).unwrap_or_default();
    let short = platform == "youtube-shorts";
    // Standalone desktop and CLI exports have the series title even when
    // an external course publisher hasn't supplied its companion file.
    let mut group = if short {
        "short"
    } else if facts.title.contains("Neuro-Symbolic Build ") {
        "build"
    } else {
        "long"
    }
    .to_owned();
    let mut description = facts.description;
    if let Some(extra) = store::read::<Companion>(&build.join(format!("{cut}.publishing.json")))?
        && extra.sha256 == sha256
    {
        if !short && extra.group == "build" {
            group = extra.group
        }
        description = extra.description;
    }
    let playlist = account
        .defaults
        .get(&group)
        .map(|p| p.id.clone())
        .unwrap_or_default();
    let fingerprint = digest(&(
        &approved.tag,
        &sha256,
        &subtitle_hash,
        platform,
        &thumbnails,
    ))?;
    let mut form = Form {
        release: approved.tag.clone(),
        fingerprint,
        channel,
        title: facts.title,
        description,
        tags: facts.tags,
        playlist,
        thumbnail: thumbnails.keys().next().cloned().unwrap_or_default(),
        captions: !short && !subtitle.is_empty(),
        language,
        audience: None,
        altered: false,
        notify: false,
        visibility: Visibility::default(),
    };
    let mut saved = false;
    if let Some(f) = store::read::<Form>(&store.path(&approved.tag, "form"))?
        && f.fingerprint == form.fingerprint
        && f.channel == form.channel
    {
        form = f;
        saved = true;
    }
    let job = store::read::<crate::delivery::Job>(&store.path(&approved.tag, "job"))?;
    if let Some(job) = &job {
        if job.form.fingerprint != form.fingerprint || job.form.channel != form.channel {
            return Err(
                "Connect the original channel and restore the original release to resume".into(),
            );
        }
        form = job.form.clone();
    }
    Ok(Package {
        form,
        cut: cut.into(),
        platform: platform.into(),
        group,
        video: facts.video,
        sha256,
        seconds,
        thumbnails,
        subtitle,
        subtitle_hash,
        saved,
        publication: job.map(|j| j.told()),
    })
}

pub fn save(dir: &Path, cut: &str, platform: &str, form: &Form) -> Result<()> {
    let store = Store::new(dir)?;
    let _lock = store.lock()?;
    let package = prepare(dir, cut, platform)?;
    package.verify(form)?;
    if package.publication.is_some() {
        return Err("This upload already started".into());
    }
    store::write(&store.path(&form.release, "form"), form)
}
