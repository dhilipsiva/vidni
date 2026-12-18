//! YouTube adapter. Save the session before sending bytes and reconcile an
//! uncertain response with the server's acknowledged Range before continuing.
use crate::{
    Form, Result, Visibility,
    account::item_id,
    api::{Api, Reply},
    io,
};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
};

const CHUNK: usize = 8 * 1024 * 1024;
pub(crate) trait Destination {
    fn begin(&self, form: &Form, size: u64) -> Result<String>;
    fn transfer(
        &self,
        session: &str,
        file: &mut File,
        size: u64,
        resume: bool,
        progress: &mut dyn FnMut(u64) -> Result<()>,
    ) -> Result<String>;
    fn captions(&self, id: &str, form: &Form, srt: &[u8]) -> Result<()>;
    fn thumbnail(&self, id: &str, bytes: &[u8]) -> Result<()>;
    fn inspect(&self, id: &str, channel: &str) -> Result<Value>;
    fn visibility(&self, id: &str, current: &Value, choice: &Visibility) -> Result<()>;
}

enum Acknowledgement {
    Offset(u64),
    Id(String),
}

fn acknowledged(reply: Reply, total: u64) -> Result<Acknowledgement> {
    match reply.status {
        308 => {
            let next = match reply.header("range") {
                None => 0,
                Some(range) => range
                    .strip_prefix("bytes=0-")
                    .and_then(|s| s.parse::<u64>().ok())
                    .and_then(|n| n.checked_add(1))
                    .filter(|n| *n < total)
                    .ok_or("Invalid YouTube upload offset")?,
            };
            Ok(Acknowledgement::Offset(next))
        }
        404 | 410 => Err(
            "Upload session expired. Check YouTube Studio for this video before restarting.".into(),
        ),
        _ => Ok(Acknowledgement::Id(item_id(
            &reply.success("Video transfer")?,
        )?)),
    }
}

// A track can be queued even after the upload succeeded. Poll its ID
// without resubmitting it. Keep the video private through this step.
fn wait_for_captions(api: &Api, video: &str, track: &Value) -> Result<()> {
    let mut current = track.clone();
    for attempt in 0..=4 {
        match current["snippet"]["status"].as_str(){
            Some("serving")=>return Ok(()),
            Some("failed")=>return Err("YouTube rejected the caption track. Check the track in YouTube Studio before retrying.".into()),
            _ if attempt==4=>break,
            _=>{}
        }
        let id = item_id(track)?;
        std::thread::sleep(std::time::Duration::from_secs(5 << attempt));
        current = api
            .list(
                "captions",
                &[("part", "snippet"), ("videoId", video), ("id", &id)],
            )?
            .into_iter()
            .find(|v| v["id"] == id)
            .ok_or("The new caption track is not available yet. Retry shortly.")?;
    }
    Err("Captions are still processing. Retry to check again.".into())
}

impl Destination for Api {
    fn begin(&self, f: &Form, size: u64) -> Result<String> {
        let body = json!({"snippet":{"title":f.title,"description":f.description,"tags":f.tags},
            "status":{"privacyStatus":"private","selfDeclaredMadeForKids":f.audience,"containsSyntheticMedia":f.altered}});
        let reply=self.request("POST",&format!("/upload/youtube/v3/videos?uploadType=resumable&part=snippet,status&notifySubscribers={}",f.notify),
            &[("content-type","application/json; charset=utf-8"),("x-upload-content-type","video/mp4"),("x-upload-content-length",&size.to_string())],body.to_string().as_bytes())?;
        let location = reply.header("location").map(str::to_owned);
        reply.success("Starting private upload")?;
        let session = location.ok_or("YouTube did not open a resumable session")?;
        self.session(&session)?;
        Ok(session)
    }
    fn transfer(
        &self,
        session: &str,
        file: &mut File,
        total: u64,
        resume: bool,
        progress: &mut dyn FnMut(u64) -> Result<()>,
    ) -> Result<String> {
        let mut offset = 0;
        if resume {
            let probe = self.request(
                "PUT",
                session,
                &[("content-range", &format!("bytes */{total}"))],
                b"",
            )?;
            match acknowledged(probe, total)? {
                Acknowledgement::Id(id) => return Ok(id),
                Acknowledgement::Offset(n) => {
                    offset = n;
                    progress(n)?
                }
            }
        }
        let mut buf = vec![0; CHUNK];
        while offset < total {
            file.seek(SeekFrom::Start(offset)).map_err(io)?;
            let n = (total - offset).min(CHUNK as u64) as usize;
            file.read_exact(&mut buf[..n]).map_err(io)?;
            let end = offset + n as u64 - 1;
            let reply = self.request(
                "PUT",
                session,
                &[
                    ("content-type", "video/mp4"),
                    ("content-range", &format!("bytes {offset}-{end}/{total}")),
                ],
                &buf[..n],
            )?;
            match acknowledged(reply, total)? {
                Acknowledgement::Id(id) if end + 1 == total => return Ok(id),
                Acknowledgement::Offset(next) if next > offset && next <= end + 1 => {
                    offset = next;
                    progress(offset)?
                }
                _ => {
                    return Err(
                        "Unexpected YouTube acknowledgement. Resume to check the upload.".into(),
                    );
                }
            }
        }
        Err("YouTube has not returned the video ID. Resume to check the upload.".into())
    }
    fn inspect(&self, id: &str, channel: &str) -> Result<Value> {
        let mut items = self.list(
            "videos",
            &[("part", "snippet,status,processingDetails"), ("id", id)],
        )?;
        if items.len() != 1 || items[0]["id"] != id || items[0]["snippet"]["channelId"] != channel {
            return Err("Video unavailable on the connected channel".into());
        }
        Ok(items.remove(0))
    }
    fn captions(&self, id: &str, form: &Form, srt: &[u8]) -> Result<()> {
        let name = format!("Vidni {}", form.release);
        let existing = self.list("captions", &[("part", "snippet"), ("videoId", id)])?;
        if let Some(track) = existing
            .iter()
            .find(|v| v["snippet"]["name"] == name && v["snippet"]["language"] == form.language)
        {
            return wait_for_captions(self, id, track);
        }
        let info =
            json!({"snippet":{"videoId":id,"language":form.language,"name":name,"isDraft":false}});
        let boundary = format!("vidni-{}", crate::digest(&info)?);
        let mut body=format!("--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{info}\r\n--{boundary}\r\nContent-Type: application/octet-stream\r\n\r\n").into_bytes();
        body.extend_from_slice(srt);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let response = self
            .request(
                "POST",
                "/upload/youtube/v3/captions?uploadType=multipart&part=snippet",
                &[(
                    "content-type",
                    &format!("multipart/related; boundary={boundary}"),
                )],
                &body,
            )?
            .success("Adding subtitles")?;
        wait_for_captions(self, id, &response)
    }
    fn thumbnail(&self, id: &str, bytes: &[u8]) -> Result<()> {
        self.request(
            "POST",
            &format!("/upload/youtube/v3/thumbnails/set?videoId={id}"),
            &[("content-type", "image/png")],
            bytes,
        )?
        .success("Setting thumbnail")?;
        Ok(())
    }
    fn visibility(&self, id: &str, current: &Value, choice: &Visibility) -> Result<()> {
        choice.check()?;
        if !choice.publish_at.is_empty() && current["privacyStatus"] != "private" {
            return Err("Only never-published private videos can be scheduled".into());
        }
        let mut status = json!({"privacyStatus":choice.privacy});
        // A partial status update can reset writable flags. Echo those that YouTube returned.
        for key in [
            "embeddable",
            "publicStatsViewable",
            "license",
            "selfDeclaredMadeForKids",
            "containsSyntheticMedia",
        ] {
            if !current[key].is_null() {
                status[key] = current[key].clone()
            }
        }
        if !choice.publish_at.is_empty() {
            status["publishAt"] = json!(choice.publish_at)
        }
        let response = self.change(
            "PUT",
            "videos?part=status",
            json!({"id":id,"status":status}),
        )?;
        if response["id"] != id || !choice.matches(&response["status"]) {
            return Err("YouTube did not confirm the requested visibility. Refresh the status before retrying.".into());
        }
        Ok(())
    }
}
