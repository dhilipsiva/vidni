use crate::{
    Event, Form, Package, Report, Result, Visibility,
    account::{authenticated, verify_playlist},
    api::{Api, form},
    io, prepare,
    store::{self, Store},
    youtube::Destination,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use vidni_core::{published, release};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Publication {
    pub cut: String,
    pub release: String,
    #[serde(default)]
    pub title: String,
    pub channel: String,
    pub playlist: String,
    pub updated: String,
    pub uploaded: String,
    pub video_id: String,
    pub url: String,
    pub privacy: String,
    pub publish_at: String,
    pub stage: String,
    pub error: Option<String>,
    pub complete: bool,
    pub bytes: u64,
    pub size: u64,
    pub watched: bool,
    pub listened: bool,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Job {
    pub form: Form,
    pub state: Publication,
    session: Option<String>,
    thumbnail: bool,
    captions: bool,
    placed: bool,
    applying: bool,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Submission {
    pub form: Form,
    pub confirm: String,
    pub watched: bool,
    pub listened: bool,
    #[serde(default)]
    pub retry: bool,
    /// The owner checked Studio for a duplicate after a session expired.
    #[serde(default)]
    pub restart: bool,
}

/// The address that opens a video in its playlist, or the video's own when
/// it's in none. An address with a playlist in it stays as it is.
fn listed(url: &str, id: &str, playlist: &str) -> String {
    if url.is_empty() || playlist.is_empty() || url.contains("list=") {
        url.to_owned()
    } else if url == format!("https://youtu.be/{id}") {
        format!("https://www.youtube.com/watch?v={id}&list={playlist}")
    } else {
        format!("{url}?list={playlist}")
    }
}

/// Where a public video is shared from: each page opens with the link
/// filled in, and posts nothing by itself. LinkedIn takes only the link.
pub fn share(title: &str, url: &str) -> [(&'static str, String); 3] {
    let page = |base: &str, pairs: &[(&str, &str)]| format!("{base}?{}", form(pairs));
    [
        (
            "X",
            page(
                "https://x.com/intent/tweet",
                &[("text", title), ("url", url)],
            ),
        ),
        (
            "LinkedIn",
            page(
                "https://www.linkedin.com/sharing/share-offsite/",
                &[("url", url)],
            ),
        ),
        (
            "Reddit",
            page(
                "https://www.reddit.com/submit",
                &[("url", url), ("title", title)],
            ),
        ),
    ]
}

impl Visibility {
    pub(crate) fn matches(&self, status: &Value) -> bool {
        let actual = status["publishAt"].as_str().unwrap_or_default();
        status["privacyStatus"] == self.privacy
            && (actual == self.publish_at
                || matches!((OffsetDateTime::parse(actual,&Rfc3339),OffsetDateTime::parse(&self.publish_at,&Rfc3339)),(Ok(a),Ok(b)) if a==b))
    }
}
impl Job {
    fn new(pkg: &Package, form: &Form, size: u64) -> Self {
        Self {
            form: form.clone(),
            session: None,
            thumbnail: false,
            captions: false,
            placed: false,
            applying: false,
            state: Publication {
                cut: pkg.cut.clone(),
                release: form.release.clone(),
                title: form.title.clone(),
                channel: form.channel.clone(),
                playlist: form.playlist.clone(),
                updated: release::now(),
                uploaded: String::new(),
                video_id: String::new(),
                url: String::new(),
                privacy: String::new(),
                publish_at: String::new(),
                stage: "Preparing".into(),
                error: None,
                complete: false,
                bytes: 0,
                size,
                watched: true,
                listened: true,
            },
        }
    }
    /// The upload as it is told. A job kept by an older Vidni has no title
    /// of its own, and an address without the playlist.
    pub(crate) fn told(&self) -> Publication {
        let mut p = self.state.clone();
        p.title = self.form.title.clone();
        p.url = listed(&p.url, &p.video_id, &p.playlist);
        p
    }
    fn save(&mut self, s: &Store) -> Result<()> {
        self.state.updated = release::now();
        store::write(&s.path(&self.form.release, "job"), self)
    }
    fn step(&mut self, s: &Store, report: Report<'_>, message: &str) -> Result<()> {
        self.state.stage = message.to_owned();
        self.save(s)?;
        report(Event::Status {
            message: message.to_owned(),
        });
        Ok(())
    }
    fn status(&mut self, status: &Value) -> Result<()> {
        self.state.privacy = status["privacyStatus"]
            .as_str()
            .ok_or("No visibility in YouTube response")?
            .to_owned();
        self.state.publish_at = status["publishAt"].as_str().unwrap_or_default().to_owned();
        Ok(())
    }
    fn finish(&mut self, s: &Store) -> Result<Publication> {
        self.state.complete = true;
        self.state.error = None;
        self.state.stage = if self.state.publish_at.is_empty() {
            self.state.privacy.clone()
        } else {
            "scheduled".into()
        };
        self.applying = false;
        self.save(s)?;
        Ok(self.told())
    }
}

fn completed<T>(result: Result<T>, job: &mut Job, store: &Store) -> Result<T> {
    if let Err(err) = &result {
        // A failed session start has transferred no media. Preserve the
        // editable form instead of freezing a rejected title or setting.
        if job.session.is_none() && job.state.video_id.is_empty() {
            store::write(&store.path(&job.form.release, "form"), &job.form)?;
        } else {
            job.state.error = Some(err.clone());
            job.save(store)?;
        }
    }
    result
}

pub fn deliver(
    dir: &Path,
    cut: &str,
    platform: &str,
    submission: &Submission,
    report: Report<'_>,
) -> Result<Publication> {
    let s = Store::new(dir)?;
    let _lock = s.lock()?;
    let p = prepare(dir, cut, platform)?;
    let f = &submission.form;
    p.verify(f)?;
    if submission.confirm.trim() != f.release || !submission.watched || !submission.listened {
        return Err("Review both picture and sound and type the exact release name".into());
    }
    f.check()?;
    let size = fs::metadata(p.folder(dir).join(&p.video))
        .map_err(io)?
        .len();
    let previous = store::read::<Job>(&s.path(&f.release, "job"))?;
    let mut job =
        match (previous, submission.retry) {
            (None, false) => Job::new(&p, f, size),
            (Some(old), true) if !old.state.complete => {
                let mut fixed = old.form.clone();
                fixed.visibility = f.visibility.clone();
                if fixed != *f {
                    return Err("Resume with the original release settings".into());
                }
                let mut job = old;
                job.form.visibility = f.visibility.clone();
                if submission.restart {
                    if job.session.is_none()
                        || !job.state.video_id.is_empty()
                        || !job
                            .state
                            .error
                            .as_deref()
                            .is_some_and(|s| s.contains("session expired"))
                    {
                        return Err("Only an expired session can be restarted".into());
                    }
                    job.session = None;
                    job.state.bytes = 0;
                }
                job
            }
            (None, true) => return Err("No upload to resume".into()),
            _ => return Err(
                "This release already has an upload. Check status or retry the existing upload."
                    .into(),
            ),
        };
    let list = published::read(dir)?;
    if let Some(previous) = list
        .of(cut)
        .find(|u| u.platform == platform && u.release == f.release && u.url != job.state.url)
    {
        return Err(format!(
            "{} is published on {platform} already, at {}",
            f.release, previous.url
        ));
    }
    let (api, _) = authenticated(&s, &f.channel)?;
    if !f.playlist.is_empty() {
        verify_playlist(&api, &f.playlist, &f.channel)?;
    }
    job.state.error = None;
    let result = run(&s, &api, &p, &mut job, report);
    completed(result, &mut job, &s)
}

fn run(s: &Store, api: &Api, p: &Package, j: &mut Job, report: Report<'_>) -> Result<Publication> {
    let dir = &s.project;
    let f = j.form.clone();
    if j.state.video_id.is_empty() {
        let mut file =
            crate::package::verified_video(&p.folder(dir).join(&p.video), &p.sha256, &f.release)?;
        let total = j.state.size;
        let resume = j.session.is_some();
        if !resume {
            report(Event::Status {
                message: "Opening private upload".into(),
            });
            j.session = Some(api.begin(&f, total)?);
        }
        j.step(s, report, "Uploading privately")?;
        let session = j.session.clone().ok_or("Upload session missing")?;
        let id = api.transfer(&session, &mut file, total, resume, &mut |bytes| {
            j.state.bytes = bytes;
            j.step(
                s,
                report,
                &format!("Uploading • {}%", bytes * 100 / total.max(1)),
            )
        })?;
        j.state.bytes = total;
        j.session = None;
        j.state.url = listed(&api.watch(&id), &id, &f.playlist);
        j.state.video_id = id;
        j.state.uploaded = release::now();
        j.state.privacy = "private".into();
        j.step(s, report, "Video received by YouTube")?;
    }
    // Repair a missed local write before doing any more remote work.
    let mut list = published::read(dir)?;
    if !list
        .of(&p.cut)
        .any(|u| u.url == j.state.url && u.release == f.release && u.platform == p.platform)
    {
        list.add(published::Upload {
            cut: p.cut.clone(),
            platform: p.platform.clone(),
            release: f.release.clone(),
            url: j.state.url.clone(),
            on: j.state.uploaded[..10].into(),
        });
        store::write(&dir.join(published::FILE), &list)?;
    }
    let id = j.state.video_id.clone();
    j.step(s, report, "Checking YouTube processing")?;
    let mut video = api.inspect(&id, &f.channel)?;
    let began = Instant::now();
    for _ in 0..60 {
        if video["processingDetails"]["processingStatus"] != "processing"
            && video["status"]["uploadStatus"] != "uploaded"
        {
            break;
        }
        let waited = began.elapsed().as_secs();
        report(Event::Status {
            message: format!(
                "Checking YouTube processing • {}:{:02}",
                waited / 60,
                waited % 60
            ),
        });
        std::thread::sleep(Duration::from_secs(5));
        video = api.inspect(&id, &f.channel)?;
    }
    let status = &video["status"];
    j.status(status)?;
    if matches!(
        status["uploadStatus"].as_str(),
        Some("failed" | "rejected" | "deleted")
    ) || matches!(
        video["processingDetails"]["processingStatus"].as_str(),
        Some("failed" | "terminated")
    ) {
        return Err("YouTube could not process the video. Check YouTube Studio.".into());
    }
    if video["processingDetails"]["processingStatus"] != "succeeded"
        && (status["uploadStatus"] != "processed"
            || video["processingDetails"]["processingStatus"] == "processing"
            || (p.platform == "youtube-shorts" && !f.thumbnail.is_empty()))
    {
        return Err("Video still processing. Retry to check again.".into());
    }
    if j.applying && f.visibility.matches(status) {
        return j.finish(s);
    }
    if status["privacyStatus"] != "private" || status["publishAt"].is_string() {
        return Err(
            "Visibility changed in YouTube Studio. Check the video before continuing.".into(),
        );
    }
    if !j.thumbnail && !f.thumbnail.is_empty() {
        j.step(s, report, "Setting thumbnail")?;
        let image = fs::read(p.folder(dir).join(&f.thumbnail)).map_err(io)?;
        if !image.starts_with(b"\x89PNG\r\n\x1a\n")
            || p.thumbnails.get(&f.thumbnail) != Some(&vidni_core::capture::sha256_hex(&image))
        {
            return Err("The thumbnail changed during upload".into());
        }
        api.thumbnail(&id, &image)?;
        j.thumbnail = true;
        j.save(s)?;
    }
    if !j.captions && f.captions {
        j.step(s, report, "Adding captions")?;
        let srt = fs::read(dir.join("out").join(&p.subtitle)).map_err(io)?;
        if vidni_core::capture::sha256_hex(&srt) != p.subtitle_hash {
            return Err("The caption file changed".into());
        }
        api.captions(&id, &f, &srt)?;
        j.captions = true;
        j.save(s)?;
    }
    if !j.placed && !f.playlist.is_empty() {
        j.step(s, report, "Adding to playlist")?;
        api.playlist_add(&f.playlist, &id)?;
        j.placed = true;
        j.save(s)?;
    }
    if !f.visibility.matches(status) {
        j.applying = true;
        j.step(s, report, "Applying visibility")?;
        let latest = api.inspect(&id, &f.channel)?;
        let now = &latest["status"];
        if now["privacyStatus"] != "private" || now["publishAt"].is_string() {
            return Err("Visibility changed in YouTube Studio".into());
        }
        api.visibility(&id, now, &f.visibility)?;
        j.state.privacy = f.visibility.privacy;
        j.state.publish_at = f.visibility.publish_at;
    }
    j.finish(s)
}

pub fn refresh(dir: &Path, release: &str) -> Result<Publication> {
    existing(dir, release, None)
}

pub fn set_visibility(
    dir: &Path,
    release: &str,
    choice: &Visibility,
    confirm: &str,
) -> Result<Publication> {
    if confirm.trim() != release {
        return Err("Type the exact release name to change visibility".into());
    }
    choice.check()?;
    existing(dir, release, Some(choice))
}

fn existing(dir: &Path, release: &str, change: Option<&Visibility>) -> Result<Publication> {
    let s = Store::new(dir)?;
    let _lock = s.lock()?;
    let mut job: Job =
        store::read(&s.path(release, "job"))?.ok_or("No managed upload for this release")?;
    if job.state.video_id.is_empty() {
        return Err("Resume the interrupted upload first".into());
    }
    let (api, _) = authenticated(&s, &job.state.channel)?;
    let id = job.state.video_id.clone();
    let remote = api.inspect(&id, &job.state.channel)?;
    let status = &remote["status"];
    job.status(status)?;
    if let Some(v) = change {
        if !job.state.complete {
            return Err("Finish the private upload before changing visibility".into());
        }
        if !v.matches(status) {
            api.visibility(&id, status, v)?;
        }
        job.state.privacy = v.privacy.clone();
        job.state.publish_at = v.publish_at.clone();
        job.form.visibility = v.clone();
    }
    // A refresh can be the first acknowledgement after losing the last
    // HTTP response. It also updates the form when a scheduled video goes live.
    if job.state.complete
        || job.applying
            && (job.form.visibility.matches(status)
                || (!job.form.visibility.publish_at.is_empty() && job.state.privacy == "public"))
    {
        job.form.visibility = Visibility {
            privacy: job.state.privacy.clone(),
            publish_at: job.state.publish_at.clone(),
        };
        return job.finish(&s);
    }
    job.save(&s)?;
    Ok(job.told())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
