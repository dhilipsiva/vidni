//! CLI and graphical entry points share the same release-bound operations.
use distribution::{
    Account, Event, Form, Package, Playlist, Publication, Result, Submission, Visibility,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, BufRead},
    path::{Path, PathBuf},
    process::ExitCode,
};
use vidni_core::{published, validate};
pub use vidni_distribution as distribution;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Status,
    Connect {
        client: Option<String>,
    },
    Disconnect,
    Playlists {
        channel: String,
    },
    Create {
        channel: String,
        title: String,
        privacy: String,
    },
    Remember {
        channel: String,
        group: String,
        id: String,
    },
    Prepare,
    Save {
        form: Form,
    },
    Submit {
        request: Submission,
    },
    Refresh {
        release: String,
    },
    Visibility {
        release: String,
        choice: Visibility,
        confirm: String,
    },
}
#[derive(Clone, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Answer {
    Status {
        account: Account,
        history: Vec<Publication>,
    },
    Account(Account),
    Playlists(Vec<Playlist>),
    Playlist(Playlist),
    Package(Box<Package>),
    Saved,
    Publication(Box<Publication>),
}

pub fn directory(path: &Path) -> PathBuf {
    let file = validate::project_file(path);
    file.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .to_owned()
}

pub fn perform(
    dir: &Path,
    cut: &str,
    platform: &str,
    action: Action,
    report: &mut dyn FnMut(Event),
) -> Result<Answer> {
    if crate::assistant::on() {
        return Err("an assistant never uploads or manages YouTube".into());
    }
    use distribution as d;
    Ok(match action {
        Action::Status => Answer::Status {
            account: d::account(dir)?,
            history: d::history(dir)?,
        },
        Action::Connect { client } => Answer::Account(d::connect(dir, client.as_deref(), report)?),
        Action::Disconnect => {
            d::disconnect(dir)?;
            Answer::Account(Account::default())
        }
        Action::Playlists { channel } => Answer::Playlists(d::playlists(dir, &channel)?),
        Action::Create {
            channel,
            title,
            privacy,
        } => Answer::Playlist(d::create_playlist(dir, &channel, &title, &privacy)?),
        Action::Remember { channel, group, id } => {
            Answer::Playlist(d::remember(dir, &channel, &group, &id)?)
        }
        Action::Prepare => Answer::Package(Box::new(d::prepare(dir, cut, platform)?)),
        Action::Save { form } => {
            d::save(dir, cut, platform, &form)?;
            Answer::Saved
        }
        Action::Submit { request } => {
            let before = fs::read(dir.join(published::FILE)).ok();
            let result = d::deliver(dir, cut, platform, &request, report);
            // Also account for a private upload whose extras still need retry.
            if fs::read(dir.join(published::FILE)).ok() != before {
                crate::assistant::wrote(dir, &[published::FILE])
            }
            Answer::Publication(Box::new(result?))
        }
        Action::Refresh { release } => Answer::Publication(Box::new(d::refresh(dir, &release)?)),
        Action::Visibility {
            release,
            choice,
            confirm,
        } => Answer::Publication(Box::new(d::set_visibility(
            dir, &release, &choice, &confirm,
        )?)),
    })
}

#[derive(clap::Subcommand)]
pub enum Manage {
    /// Connect one channel, optionally importing a Google Desktop client JSON.
    Connect {
        #[arg(long)]
        client: Option<PathBuf>,
    },
    /// Revoke access and clear local YouTube job data.
    Disconnect,
    /// Show the connected channel and this project's uploads.
    Status,
    /// List the signed-in channel's playlists.
    Playlists,
    /// Create a playlist after confirming its name.
    Create {
        title: String,
        #[arg(long, default_value = "private")]
        privacy: String,
    },
    /// Set a playlist default for long, short or build.
    Remember { group: String, id: String },
    /// Check an upload's current YouTube status.
    Refresh { release: String },
    /// Change visibility or schedule one completed upload.
    Visibility {
        release: String,
        #[arg(long, default_value = "private")]
        privacy: String,
        #[arg(long)]
        schedule: Option<String>,
    },
}

#[derive(clap::Args)]
pub struct Options {
    #[arg(default_value = ".")]
    path: PathBuf,
    #[arg(long, required_unless_present = "login")]
    cut: Option<String>,
    #[arg(long, default_value = "youtube")]
    platform: String,
    #[arg(long, conflicts_with = "cut")]
    login: bool,
    /// Read the proposed form as JSON without contacting YouTube.
    #[arg(long)]
    preview: bool,
    /// Use this edited preview form (JSON).
    #[arg(long)]
    form: Option<PathBuf>,
    #[arg(long)]
    save: bool,
    #[arg(long)]
    privacy: Option<String>,
    /// Schedule a private upload, e.g. 2027-03-01T19:30:00+05:30.
    #[arg(long)]
    schedule: Option<String>,
    #[arg(long)]
    playlist: Option<String>,
    #[arg(long,action=clap::ArgAction::Set)]
    made_for_kids: Option<bool>,
    /// Resume the same private video or retry an unfinished step.
    #[arg(long)]
    retry: bool,
    /// The expired session did not complete (verified in Studio).
    #[arg(long, requires = "retry")]
    restart: bool,
}

fn report(event: Event) {
    match event {
        Event::Status { message } => say!("{message}"),
        Event::Authorize { url, redirect } => {
            say!("Open this address in your browser:\n{url}");
            say!("waiting for the browser to come back to {redirect} …");
        }
    }
}
fn input() -> String {
    let mut typed = String::new();
    let _ = io::stdin().lock().read_line(&mut typed);
    typed.trim().to_string()
}
fn print(result: Result<Answer>) -> ExitCode {
    match result {
        Ok(answer) => {
            if let Answer::Publication(p) = &answer {
                say!(
                    "{}: {} is on YouTube, {}, at {}",
                    p.cut,
                    p.release,
                    p.stage,
                    p.url
                );
                if !p.publish_at.is_empty() {
                    say!("Scheduled for {}", p.publish_at)
                }
            } else {
                say!(
                    "{}",
                    serde_json::to_string_pretty(&answer).expect("serializable answer")
                )
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            tell!("vidni: {e}");
            ExitCode::FAILURE
        }
    }
}
pub fn manage(path: &Path, command: Manage) -> ExitCode {
    print((|| {
        let dir = directory(path);
        let channel = || {
            distribution::account(&dir)?
                .channel
                .map(|c| c.id)
                .ok_or_else(|| "Connect YouTube first".to_string())
        };
        let action = match command {
            Manage::Connect { client } => Action::Connect {
                client: client
                    .map(fs::read_to_string)
                    .transpose()
                    .map_err(|e| e.to_string())?,
            },
            Manage::Disconnect => {
                say!(
                    "Type disconnect to revoke access and clear local upload history and saved forms"
                );
                if input() != "disconnect" {
                    return Err("Cancelled".into());
                }
                Action::Disconnect
            }
            Manage::Status => Action::Status,
            Manage::Playlists => Action::Playlists {
                channel: channel()?,
            },
            Manage::Remember { group, id } => Action::Remember {
                channel: channel()?,
                group,
                id,
            },
            Manage::Create { title, privacy } => {
                let channel = channel()?;
                say!(
                    "Create {privacy} playlist {title:?} on {channel}. Type the playlist title to confirm."
                );
                if input() != title {
                    return Err("Cancelled".into());
                }
                Action::Create {
                    channel,
                    title,
                    privacy,
                }
            }
            Manage::Refresh { release } => Action::Refresh { release },
            Manage::Visibility {
                release,
                privacy,
                schedule,
            } => {
                let channel = channel()?;
                let item = distribution::history(&dir)?
                    .into_iter()
                    .find(|p| p.release == release && p.channel == channel)
                    .ok_or("No such upload on this channel")?;
                let choice = Visibility {
                    privacy,
                    publish_at: schedule.unwrap_or_default(),
                };
                choice.check()?;
                say!(
                    "{} • {channel} • {} {}. Type {release} to change visibility.",
                    item.url,
                    choice.privacy,
                    choice.publish_at
                );
                Action::Visibility {
                    release,
                    choice,
                    confirm: input(),
                }
            }
        };
        perform(&dir, "", "", action, &mut report)
    })())
}

pub fn upload(opts: Options) -> ExitCode {
    if opts.login {
        return manage(&opts.path, Manage::Connect { client: None });
    }
    let result = run(opts);
    match result {
        Ok(None) => ExitCode::SUCCESS,
        other => print(other.map(Option::unwrap)),
    }
}
fn run(opts: Options) -> Result<Option<Answer>> {
    let dir = directory(&opts.path);
    let cut = opts.cut.as_deref().ok_or("Choose a cut")?;
    let platform = &opts.platform;
    let p = distribution::prepare(&dir, cut, platform)?;
    let mut f = p.form;
    if let Some(path) = opts.form {
        f = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    }
    if let Some(privacy) = opts.privacy {
        f.visibility = Visibility {
            privacy,
            publish_at: String::new(),
        }
    }
    if let Some(time) = opts.schedule {
        f.visibility.publish_at = time
    }
    if let Some(id) = opts.playlist {
        f.playlist = id
    }
    if let Some(value) = opts.made_for_kids {
        f.audience = Some(value)
    }
    if opts.preview {
        say!(
            "{}",
            serde_json::to_string_pretty(&f).expect("serializable form")
        );
        return Ok(None);
    }
    if opts.save {
        return perform(&dir, cut, platform, Action::Save { form: f }, &mut report).map(Some);
    }
    f.visibility.check()?;
    if let Some(previous) = published::read(&dir)?
        .of(cut)
        .find(|u| u.platform == *platform && u.release == f.release)
        && !opts.retry
    {
        return Err(format!(
            "{} is published on {platform} already, at {}. Use --retry for unfinished steps.",
            f.release, previous.url
        ));
    }
    let account = distribution::account(&dir)?
        .channel
        .ok_or("Connect the channel with vidni upload --login")?;
    if f.audience.is_none() {
        say!("Is this video made for kids? Type yes or no.");
        f.audience = Some(match input().as_str() {
            "yes" => true,
            "no" => false,
            _ => return Err("Choose an audience".into()),
        });
    }
    f.check()?;
    say!(
        "{} ({}) • {} • {:.1} seconds\n{}\n{}",
        account.title,
        account.id,
        p.video,
        p.seconds,
        serde_json::to_string_pretty(&f).unwrap(),
        distribution::NOTICE
    );
    say!(
        "Confirm that you watched and listened to this final cut. Vidni will upload privately, add selected extras, then apply the visibility shown above."
    );
    say!("type the release's name to upload it, or anything else to stop:");
    let confirm = input();
    if confirm != f.release {
        return Err("nothing was uploaded".into());
    }
    let request = Submission {
        form: f,
        confirm,
        watched: true,
        listened: true,
        retry: opts.retry,
        restart: opts.restart,
    };
    perform(&dir, cut, platform, Action::Submit { request }, &mut report).map(Some)
}

/// A local, single-operation mailbox shared by the desktop and course Studio.
/// It exposes only progress, safe result data and a transient authorization link.
#[derive(Clone, Default)]
pub struct Worker(std::sync::Arc<std::sync::Mutex<Progress>>);
#[derive(Clone, Default, Serialize)]
pub struct Progress {
    pub id: u64,
    pub running: bool,
    pub event: Option<Event>,
    pub error: Option<String>,
    pub answer: Option<Answer>,
}
impl Worker {
    pub fn current(&self) -> Progress {
        self.0.lock().unwrap().clone()
    }
    pub fn busy(&self) -> bool {
        self.0.lock().unwrap().running
    }
    pub fn start(
        &self,
        work: impl FnOnce(&mut dyn FnMut(Event)) -> Result<Answer> + Send + 'static,
    ) -> Result<u64> {
        if crate::assistant::on() {
            return Err("YouTube is available only to the owner".into());
        }
        let mut p = self.0.lock().unwrap();
        if p.running {
            return Err("Another YouTube operation is in progress".into());
        }
        let id = p.id + 1;
        *p = Progress {
            id,
            running: true,
            ..Default::default()
        };
        drop(p);
        let shared = self.clone();
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                work(&mut |e| shared.0.lock().unwrap().event = Some(e))
            }))
            .unwrap_or_else(|_| {
                Err("YouTube operation interrupted. Check the saved status.".into())
            });
            let mut p = shared.0.lock().unwrap();
            p.running = false;
            p.event = None;
            match result {
                Ok(answer) => p.answer = Some(answer),
                Err(e) => p.error = Some(e),
            }
        });
        Ok(id)
    }
}
