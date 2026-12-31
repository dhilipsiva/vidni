//! A loopback-only YouTube service. All media and authorization data are fixtures.
use super::*;
use crate::api::form;
use crate::youtube::Destination;
use serde_json::json;
use std::{
    io::{Read, Write},
    sync::mpsc,
};
/// A made-up API on this machine: it answers each request with the
/// next of `replies`, and hands each request over as it came.
fn api(replies: Vec<String>) -> (String, mpsc::Receiver<String>) {
    api_at(|_| replies)
}

/// As [`api`], with replies that name the API's own address.
fn api_at(replies: impl FnOnce(&str) -> Vec<String>) -> (String, mpsc::Receiver<String>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let replies = replies(&base);
    let (seen, requests) = mpsc::channel();
    std::thread::spawn(move || {
        for reply in replies {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut request = Vec::new();
            let mut block = [0u8; 65536];
            // The head, then as many bytes as it says the body has.
            let (mut head_end, mut length) = (None, 0usize);
            loop {
                let n = stream.read(&mut block).unwrap_or(0);
                if n == 0 {
                    break;
                }
                request.extend_from_slice(&block[..n]);
                if head_end.is_none()
                    && let Some(at) = request.windows(4).position(|w| w == b"\r\n\r\n")
                {
                    head_end = Some(at + 4);
                    let head = String::from_utf8_lossy(&request[..at]).to_lowercase();
                    length = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or(0);
                    if head.contains("expect: 100-continue") {
                        let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
                    }
                }
                if head_end.is_some_and(|end| request.len() >= end + length) {
                    break;
                }
            }
            let _ = seen.send(String::from_utf8_lossy(&request).into_owned());
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (base, requests)
}

fn reply(status: &str, headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{headers}Connection: close\r\n\r\n{body}",
        body.len()
    )
}

fn ok(v: Value) -> String {
    reply("200 OK", "", &v.to_string())
}
fn mock(base: &str) -> Api {
    Api::configure(Some(base.to_string()), true).unwrap()
}

#[test]
fn channel_configuration_errors_point_to_the_api_library_without_echoing_google_messages() {
    let refused = |error: Value| reply("403 Forbidden", "", &json!({"error":error}).to_string());
    let disabled = |consumer: &str| {
        json!({
            "reason":"SERVICE_DISABLED",
            "metadata":{"service":"youtube.googleapis.com","consumer":consumer,
                "activationUrl":"https://example.invalid/private"}
        })
    };
    let (base, _requests) = api(vec![
        refused(json!({"errors":[{"reason":"accessNotConfigured"}],"message":"private"})),
        refused(json!({"details":[{"reason":"OTHER"}, disabled("projects/123456789")]})),
        refused(json!({"details":[disabled("projects/123&private=true")]})),
        refused(json!({"errors":[{"reason":"insufficientPermissions"}]})),
    ]);
    let api = mock(&base);
    let lookup = || api.list("channels", &[("mine", "true")]).unwrap_err();
    let library = "https://console.cloud.google.com/apis/library/youtube.googleapis.com";
    let old = lookup();
    assert!(old.contains("channels failed (HTTP 403, accessNotConfigured)"));
    assert!(old.contains("YouTube Data API v3") && old.ends_with(library));
    assert!(!old.contains("private"));
    let detailed = lookup();
    assert!(detailed.ends_with(&format!("{library}?project=123456789")));
    assert!(!detailed.contains("private"));
    assert!(lookup().ends_with(library));
    let permissions = lookup();
    assert!(permissions.contains("Reconnect") && !permissions.contains(library));
}

fn package(dir: &Path) -> (Store, Package) {
    let s = Store {
        credentials: dir.join("test.json"),
        root: dir.join("owner"),
        project: dir.join("project"),
        key: "existing".into(),
    };
    let f = Form {
        release: "long-r2".into(),
        fingerprint: "test".into(),
        channel: "channel1".into(),
        title: "A \"title\"".into(),
        description: "One line\nAnd another".into(),
        tags: vec!["some words".into()],
        playlist: "PLfull".into(),
        thumbnail: String::new(),
        captions: false,
        language: "en".into(),
        audience: Some(false),
        altered: true,
        notify: false,
        visibility: Visibility {
            privacy: "public".into(),
            publish_at: String::new(),
        },
    };
    let p = Package {
        form: f,
        cut: "long".into(),
        platform: "youtube".into(),
        group: "long".into(),
        video: "long.mp4".into(),
        sha256: vidni_core::capture::sha256_hex(b"video"),
        seconds: 30.0,
        thumbnails: Default::default(),
        subtitle: "long.en.srt".into(),
        subtitle_hash: vidni_core::capture::sha256_hex(b"captions"),
        saved: false,
        publication: None,
    };
    fs::create_dir_all(p.folder(&s.project)).unwrap();
    fs::write(p.folder(&s.project).join(&p.video), b"video").unwrap();
    fs::write(s.project.join("out/long.en.srt"), b"captions").unwrap();
    (s, p)
}

#[test]
fn interrupted_upload_probes_and_resumes_at_the_acknowledged_offset() {
    let (base, seen) = api(vec![
        reply("308 Resume Incomplete", "Range: bytes=0-1\r\n", ""),
        ok(json!({"id":"video_id"})),
    ]);
    let mut file = tempfile::tempfile().unwrap();
    file.write_all(b"video").unwrap();
    let mut offsets = vec![];
    let id = mock(&base)
        .transfer(&format!("{base}/session"), &mut file, 5, true, &mut |n| {
            offsets.push(n);
            Ok(())
        })
        .unwrap();
    assert_eq!(id, "video_id");
    assert_eq!(offsets, [2]);
    let requests = seen.iter().collect::<Vec<_>>();
    assert!(
        requests[0]
            .to_lowercase()
            .contains("content-range: bytes */5")
    );
    assert!(
        requests[1]
            .to_lowercase()
            .contains("content-range: bytes 2-4/5")
    );
    assert!(requests[1].ends_with("deo"));
}

#[test]
fn expired_or_already_complete_session_never_reuploads() {
    let (base, seen) = api(vec![
        reply("404 Not Found", "", ""),
        ok(json!({"id":"previous"})),
    ]);
    let api = mock(&base);
    let mut file = tempfile::tempfile().unwrap();
    let mut probe = || {
        api.transfer(
            &format!("{base}/session"),
            &mut file,
            500,
            true,
            &mut |_| Ok(()),
        )
    };
    assert!(probe().unwrap_err().contains("session expired"));
    assert_eq!(probe().unwrap(), "previous");
    for request in seen.iter() {
        assert!(
            request
                .to_lowercase()
                .contains("content-range: bytes */500")
        );
    }
}

#[test]
fn failure_after_upload_resumes_same_private_video_before_publication() {
    let dir = tempfile::tempdir().unwrap();
    let (s, p) = package(dir.path());
    let _lock = s.lock().unwrap();
    assert!(s.lock().is_err());
    let mut j = Job::new(&p, &p.form, 5);
    let private = ok(
        json!({"items":[{"id":"v1","snippet":{"channelId":"channel1"},"status":{"privacyStatus":"private","embeddable":true,"publicStatsViewable":true,"uploadStatus":"processed"}}]}),
    );
    let (base, seen) = api_at(|base| {
        vec![
            reply("200 OK", &format!("Location: {base}/session\r\n"), ""),
            ok(json!({"id":"v1"})),
            private.clone(),
            ok(json!({"items":[]})),
            reply(
                "403 Forbidden",
                "",
                r#"{"error":{"errors":[{"reason":"quotaExceeded"}]}}"#,
            ),
            private.clone(),
            ok(json!({"items":[{"id":"alreadyAdded"}]})),
            private,
            ok(json!({"id":"v1","status":{"privacyStatus":"public"}})),
        ]
    });
    let api = mock(&base);
    let result = run(&s, &api, &p, &mut j, &mut |_| {});
    assert!(
        completed(result, &mut j, &s)
            .unwrap_err()
            .contains("quotaExceeded")
    );
    let mut resumed: Job = store::read(&s.path(&p.form.release, "job"))
        .unwrap()
        .unwrap();
    assert_eq!(resumed.state.privacy, "private");
    assert!(!resumed.state.complete);
    assert_eq!(resumed.state.video_id, "v1");
    assert!(resumed.session.is_none());
    run(&s, &api, &p, &mut resumed, &mut |_| {}).unwrap();
    assert!(resumed.state.complete);
    assert_eq!(resumed.state.privacy, "public");
    let requests = seen.iter().collect::<Vec<_>>();
    assert_eq!(requests.len(), 9);
    let body = |n: usize| {
        serde_json::from_str::<Value>(requests[n].split_once("\r\n\r\n").unwrap().1).unwrap()
    };
    assert!(requests[0].contains("notifySubscribers=false"));
    assert_eq!(body(0)["snippet"]["title"], p.form.title);
    assert_eq!(body(0)["snippet"]["description"], p.form.description);
    assert_eq!(body(0)["status"]["containsSyntheticMedia"], true);
    assert_eq!(body(0)["status"]["privacyStatus"], "private");
    assert_eq!(body(8)["status"]["privacyStatus"], "public");
    assert_eq!(body(8)["status"]["embeddable"], true);
    assert_eq!(
        requests
            .iter()
            .filter(|r| r.starts_with("PUT /session"))
            .count(),
        1
    );
    let uploads = published::read(&s.project).unwrap().uploads;
    assert_eq!(uploads.len(), 1);
    // The address opens the video in its playlist, wherever it is told.
    let address = format!("{base}/watch/v1?list=PLfull");
    assert_eq!(uploads[0].url, address);
    let told = s.history().unwrap();
    assert_eq!((&told[0].url, &told[0].title), (&address, &p.form.title));
    assert!(
        !fs::read_to_string(s.project.join("published.json"))
            .unwrap()
            .contains("session")
    );
}

#[test]
fn oauth_and_upload_addresses_are_bound_to_the_expected_service() {
    assert!(Api::configure(Some("http://127.0.0.1:1234".into()), false).is_err());
    assert!(Api::configure(Some("https://example.org".into()), true).is_err());
    let api = Api::configure(None, false).unwrap();
    assert!(
        api.session("https://www.googleapis.com/upload/test?upload_id=secret")
            .is_ok()
    );
    for uri in [
        "http://www.googleapis.com/upload",
        "https://www.googleapis.com.attacker.invalid/a",
        "https://example.org/",
        "https://www.googleapis.com@evil.invalid/a",
    ] {
        assert!(api.session(uri).is_err());
    }
    assert_eq!(
        form(&[("a", "x y&z=1/2+3"), ("b", "é")]),
        "a=x%20y%26z%3D1%2F2%2B3&b=%C3%A9"
    );
}

#[test]
fn caption_track_is_idempotent_and_channel_mismatch_blocks_changes() {
    let dir = tempfile::tempdir().unwrap();
    let (_, p) = package(dir.path());
    let (base, seen) = api(vec![
        ok(
            json!({"items":[{"snippet":{"name":"Vidni long-r2","language":"en","status":"serving"}}]}),
        ),
        ok(json!({"items":[{"id":"vid123","snippet":{"channelId":"different"}}]})),
        reply(
            "400 Bad Request",
            "",
            r#"{"error":"invalid_grant","error_description":"never echo this"}"#,
        ),
    ]);
    let mut api = mock(&base);
    api.captions("vid123", &p.form, b"file").unwrap();
    assert!(api.inspect("vid123", "channel1").is_err());
    let err = api
        .oauth("token", &[("refresh_token", "private")])
        .unwrap_err();
    assert!(err.contains("Reconnect"));
    assert!(!err.contains("never echo"));
    assert_eq!(
        seen.iter().filter(|r| r.contains("POST /upload/")).count(),
        0
    );
}

#[test]
fn scheduling_requires_a_future_private_cut_and_a_positive_acknowledgement() {
    let mut v = Visibility {
        privacy: "private".into(),
        publish_at: "2000-01-01T00:00:00Z".into(),
    };
    assert!(v.check().is_err());
    v.publish_at = "2099-02-01T19:00:00+05:30".into();
    let (base, seen) = api(vec![ok(
        json!({"id":"vid","status":{"privacyStatus":"private","publishAt":"2099-02-01T13:30:00Z"}}),
    )]);
    let api = mock(&base);
    assert!(
        api.visibility("vid", &json!({"privacyStatus":"public"}), &v)
            .is_err()
    );
    api.visibility(
        "vid",
        &json!({"privacyStatus":"private","embeddable":true}),
        &v,
    )
    .unwrap();
    let request = seen.recv().unwrap();
    assert!(request.contains("2099-02-01T19:00:00+05:30"));
    assert!(request.contains("\"privacyStatus\":\"private\""));
    v.privacy = "unlisted".into();
    assert!(v.check().is_err());
}
#[test]
fn validation_rejects_a_wrong_release_unset_audience_and_link_placeholders() {
    let dir = tempfile::tempdir().unwrap();
    let (_, p) = package(dir.path());
    let mut f = p.form.clone();
    f.release = "long-r3".into();
    assert!(p.verify(&f).is_err());
    f.audience = None;
    assert!(f.check().is_err());
    f.audience = Some(true);
    f.description = "Watch [YouTube link]".into();
    assert!(f.check().is_err());
}

#[test]
fn a_finished_video_has_no_caption_track_to_ask_for() {
    let dir = tempfile::tempdir().unwrap();
    let (_, mut p) = package(dir.path());
    let mut f = p.form.clone();
    f.captions = true;
    // A build's own video comes with its captions, and a finished one
    // with none: the file would be read out of step with it.
    p.verify(&f).unwrap();
    (p.subtitle, p.subtitle_hash) = Default::default();
    let refusal = p.verify(&f).unwrap_err();
    assert!(refusal.contains("has no caption file"), "{refusal}");
    f.captions = false;
    p.verify(&f).unwrap();
}

#[test]
fn rejected_session_keeps_the_form_editable() {
    let dir = tempfile::tempdir().unwrap();
    let (s, p) = package(dir.path());
    let _lock = s.lock().unwrap();
    let mut job = Job::new(&p, &p.form, 5);
    let (base, seen) = api(vec![reply(
        "400 Bad Request",
        "",
        r#"{"error":{"errors":[{"reason":"invalidTitle"}]}}"#,
    )]);
    let attempt = run(&s, &mock(&base), &p, &mut job, &mut |_| {});
    assert!(
        completed(attempt, &mut job, &s)
            .unwrap_err()
            .contains("invalidTitle")
    );
    assert_eq!(seen.iter().count(), 1);
    assert!(s.history().unwrap().is_empty());
    let saved: Form = store::read(&s.path(&p.form.release, "form"))
        .unwrap()
        .unwrap();
    assert_eq!(saved, p.form);
    assert!(published::read(&s.project).unwrap().uploads.is_empty());
}

#[test]
fn an_address_opens_the_video_in_its_playlist() {
    let short = "https://youtu.be/v-1_a";
    let long = "https://www.youtube.com/watch?v=v-1_a&list=PL1";
    assert_eq!(listed(short, "v-1_a", "PL1"), long);
    assert_eq!(listed(long, "v-1_a", "PL1"), long);
    assert_eq!(listed(short, "v-1_a", ""), short);
    assert_eq!(listed("", "", "PL1"), "");
}

#[test]
fn an_upload_kept_by_an_older_vidni_is_told_with_its_playlist_and_title() {
    let dir = tempfile::tempdir().unwrap();
    let (s, p) = package(dir.path());
    let _lock = s.lock().unwrap();
    let mut job = Job::new(&p, &p.form, 5);
    job.state.video_id = "v1".into();
    job.state.url = "https://youtu.be/v1".into();
    let mut kept = serde_json::to_value(&job).unwrap();
    kept["state"].as_object_mut().unwrap().remove("title");
    store::write(&s.path(&p.form.release, "job"), &kept).unwrap();
    let told = &s.history().unwrap()[0];
    assert_eq!(told.url, "https://www.youtube.com/watch?v=v1&list=PLfull");
    assert_eq!(told.title, p.form.title);
}

#[test]
fn sharing_pages_carry_the_whole_link() {
    let url = "https://www.youtube.com/watch?v=v1&list=PL1";
    let link = "https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3Dv1%26list%3DPL1";
    assert_eq!(
        share("Rules & models", url).map(|(_, page)| page),
        [
            format!("https://x.com/intent/tweet?text=Rules%20%26%20models&url={link}"),
            format!("https://www.linkedin.com/sharing/share-offsite/?url={link}"),
            format!("https://www.reddit.com/submit?url={link}&title=Rules%20%26%20models"),
        ]
    );
}
