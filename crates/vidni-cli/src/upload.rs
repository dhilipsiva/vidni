//! CLI and graphical entry points share the same release-bound operations.
use distribution::{
    Account, Event, Form, Package, Playlist, Publication, Result, Submission, Visibility,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, BufRead, IsTerminal, Write},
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
    /// youtube or youtube-shorts. Default: the one the cut is made for.
    #[arg(long)]
    platform: Option<String>,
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
    /// Resume an unfinished upload. An upload that stopped is resumed
    /// without this too.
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

/// How an upload is going. In a terminal, a step that is counting is
/// written over in place. Anywhere else each step is a line, once.
#[derive(Default)]
struct Steps {
    step: String,
    open: bool,
}
impl Steps {
    fn show(&mut self, event: Event) {
        let Event::Status { message } = event else {
            self.end();
            return report(event);
        };
        let step = message.split(" • ").next().unwrap_or_default();
        if io::stdout().is_terminal() {
            if step != self.step {
                self.end();
            }
            let mut out = io::stdout();
            let _ = write!(out, "\r\x1b[2K  {message}");
            let _ = out.flush();
            self.open = true;
        } else if step != self.step {
            say!("  {step}");
        }
        self.step = step.to_owned();
    }
    fn end(&mut self) {
        if self.open {
            let _ = writeln!(io::stdout());
            self.open = false;
        }
    }
}

/// What the person types after `question`. None when nobody can: the
/// input has ended.
fn ask(question: &str) -> Option<String> {
    let mut out = io::stdout();
    let _ = write!(out, "{question} ");
    let _ = out.flush();
    let mut typed = String::new();
    match io::stdin().lock().read_line(&mut typed) {
        Ok(n) if n > 0 => Some(typed.trim().to_owned()),
        _ => {
            let _ = writeln!(out);
            None
        }
    }
}

/// Whether the person types the name of `release`. A slip is asked about
/// again, and Enter alone stops.
fn confirmed(release: &str) -> bool {
    let mut question = format!(
        "If you've watched and listened to this final cut, type {release} to upload it. To stop, press Enter:"
    );
    loop {
        match ask(&question).as_deref() {
            Some(typed) if typed == release => return true,
            None | Some("" | "stop" | "no") => return false,
            Some(_) => {
                question = format!(
                    "That isn't {release}, so nothing was uploaded. Type {release}, or press Enter to stop:"
                )
            }
        }
    }
}

fn yes_or_no(question: &str) -> Option<bool> {
    loop {
        match ask(question)?.as_str() {
            "yes" | "y" => return Some(true),
            "no" | "n" => return Some(false),
            _ => {}
        }
    }
}

fn length(seconds: f64) -> String {
    let whole = seconds.round() as u64;
    format!("{}:{:02}", whole / 60, whole % 60)
}

/// A playlist by its name, so that a wrong one is seen. When YouTube
/// can't say, its ID has to do.
fn playlist(dir: &Path, account: &Account, channel: &str, id: &str) -> String {
    if id.is_empty() {
        return "none".into();
    }
    let known = account.defaults.values().find(|p| p.id == id).cloned();
    known
        .or_else(|| {
            let all = distribution::playlists(dir, channel).ok()?;
            all.into_iter().find(|p| p.id == id)
        })
        .map(|p| format!("{} ({id})", p.title))
        .unwrap_or_else(|| id.to_owned())
}

/// Everything YouTube will be told, to read before the upload.
fn review(channel: &str, playlist: &str, p: &Package, f: &Form) {
    let yes = |value: bool| if value { "yes" } else { "no" }.to_owned();
    let or = |value: &str, none: &str| if value.is_empty() { none } else { value }.to_owned();
    let captions = if f.captions {
        format!("a separate track, in {}", f.language)
    } else {
        "no separate track".into()
    };
    let visibility = match f.visibility.publish_at.as_str() {
        "" if f.visibility.privacy == "private" => "private".into(),
        "" => format!("{}, once everything else has worked", f.visibility.privacy),
        at => format!("private, then public at {at}"),
    };
    // The description comes first: it can be long, and the settings are
    // what has to be in sight of the question.
    say!(
        "\nReady to upload {} to YouTube, with this description:\n",
        f.release
    );
    for line in f.description.lines() {
        say!("{}", format!("  {line}").trim_end());
    }
    say!("\nAnd these settings:\n");
    for (name, value) in [
        ("Channel", channel.to_owned()),
        ("File", format!("{}, {}", p.video, length(p.seconds))),
        ("Title", f.title.clone()),
        ("Playlist", playlist.to_owned()),
        ("Thumbnail", or(&f.thumbnail, "YouTube picks a frame")),
        ("Captions", captions),
        ("Tags", or(&f.tags.join(", "), "none")),
        ("Visibility", visibility),
        ("Tell subscribers", yes(f.notify)),
        ("Made for kids", yes(f.audience == Some(true))),
        ("Altered content", yes(f.altered)),
    ] {
        say!("  {name:<18}{value}");
    }
}

/// Where an upload is, and where to share it once anyone can watch it.
fn uploaded(p: &Publication) {
    say!(
        "\n{}: {} is on YouTube, {}, at {}",
        p.cut,
        p.release,
        p.stage,
        p.url
    );
    if !p.publish_at.is_empty() {
        say!("Scheduled for {}", p.publish_at)
    }
    if let Some(error) = p.error.as_ref().filter(|_| !p.complete) {
        say!("It isn't finished: {error}")
    }
    if p.complete && p.privacy == "public" {
        say!("\nTo share it, open one of these. Nothing is posted until you post it.");
        for (site, page) in distribution::share(&p.title, &p.url) {
            say!("  {site:<10}{page}");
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
                uploaded(p);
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
    let platform = opts
        .platform
        .as_deref()
        .unwrap_or_else(|| distribution::platform(&dir, cut));
    let p = distribution::prepare(&dir, cut, platform)?;
    let mut f = p.form.clone();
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
    let begun = p.publication.as_ref().filter(|u| !u.complete);
    let mut retry = opts.retry || begun.is_some();
    if let Some(previous) = published::read(&dir)?
        .of(cut)
        .find(|u| u.platform == platform && u.release == f.release)
        && !retry
    {
        return Err(format!(
            "{} is published on {platform} already, at {}",
            f.release, previous.url
        ));
    }
    let account = distribution::account(&dir)?;
    let channel = account
        .channel
        .clone()
        .ok_or("Connect the channel with vidni upload --login")?;
    if f.audience.is_none() {
        f.audience =
            Some(yes_or_no("Is this video made for kids? yes or no:").ok_or("Choose an audience")?);
    }
    f.check()?;
    match begun {
        Some(begun) => {
            say!("\nCarrying on with {}: {}", f.release, f.title);
            say!("  It stopped at: {}", begun.stage);
        }
        None => review(
            &channel.title,
            &playlist(&dir, &account, &channel.id, &f.playlist),
            &p,
            &f,
        ),
    }
    say!("\n{}\n", distribution::NOTICE);
    if !confirmed(&f.release) {
        return Err(match begun {
            Some(_) => "stopped; run this again to carry on".into(),
            None => "nothing was uploaded".into(),
        });
    }
    say!("\nKeep this open. YouTube can take minutes to process a video.");
    let mut restart = opts.restart;
    loop {
        let request = Submission {
            form: f.clone(),
            confirm: f.release.clone(),
            watched: true,
            listened: true,
            retry,
            restart,
        };
        let mut steps = Steps::default();
        let result = perform(&dir, cut, platform, Action::Submit { request }, &mut |e| {
            steps.show(e)
        });
        steps.end();
        let error = match result {
            Ok(answer) => return Ok(Some(answer)),
            Err(error) => error,
        };
        // With no upload to go on with, trying again would only repeat it.
        let mut history = distribution::history(&dir)?.into_iter();
        if !history.any(|u| u.release == f.release && !u.complete) {
            return Err(error);
        }
        tell!("vidni: {error}");
        if error.starts_with("Setting thumbnail") {
            say!(
                "YouTube takes your own thumbnail only on a verified account: https://www.youtube.com/verify"
            );
        }
        // Only the person can see whether an expired session left a video.
        restart = error.contains("session expired");
        let (question, go_on) = if restart {
            (
                "Look for this video in YouTube Studio. If it isn't there, type restart to send it again. To stop, press Enter:",
                "restart",
            )
        } else {
            (
                "It isn't finished. Press Enter to try again, or type stop:",
                "",
            )
        };
        if ask(question).as_deref() != Some(go_on) {
            return Err("it isn't finished; run this again to carry on".into());
        }
        retry = true;
    }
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
