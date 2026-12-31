//! A small project from draft to approved through the `vidni` command
//! (TODO.md, P3-VIDNI-06), with the real tools: Piper and its pinned voice,
//! Chromium, ffmpeg, unshare and taskset, as the dev shell has them
//! (`just test-build`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use vidni_core::takes;

#[path = "shared/flow.rs"]
mod flow;
use flow::{CARD, PROJECT, ok_in, vidni};

/// Runs the `vidni` binary.
fn binary(args: &[&str], cwd: Option<&Path>) -> (Option<i32>, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_vidni"));
    command.args(args);
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    let out = command.output().unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
#[ignore = "needs Piper and its voice, Chromium, ffmpeg, unshare and taskset; run `just test-build`"]
fn a_project_goes_from_draft_to_approved_and_its_builds_repeat() {
    flow::a_project_goes_from_draft_to_approved_and_its_builds_repeat(binary);
}

#[test]
#[ignore = "needs Piper and its voice, ffmpeg and unshare; run `just test-build`"]
fn offline_a_page_on_the_web_isnt_captured() {
    flow::through(binary);
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    let web = PROJECT.replace(
        "kind = \"page\"\nurl = \"card.html?c=1&r={aspect}\"",
        "kind = \"web\"\nurl = \"https://example.com\"",
    );
    fs::write(dir.join("vidni.toml"), web).unwrap();
    fs::write(dir.join("card.html"), CARD).unwrap();
    let (code, stdout, stderr) = vidni(dir, &["draft", "--offline"]);
    assert_eq!(code, Some(1), "{stdout}\n{stderr}");
    assert!(
        stderr.ends_with(
            "vidni: offline, and 1 capture of web pages isn't taken yet (the first: line main-1)\n"
        ),
        "{stderr}"
    );
    assert!(!dir.join("build/captures").exists());
}

/// A PNG's size and its pixels as rgb24, read by ffmpeg.
fn image_of(png: &Path) -> ((u32, u32), Vec<u8>) {
    let probe = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "stream=width,height"])
        .args(["-of", "csv=p=0"])
        .arg(png)
        .output()
        .unwrap();
    let size: Vec<u32> = String::from_utf8_lossy(&probe.stdout)
        .trim()
        .split(',')
        .map(|n| n.parse().unwrap())
        .collect();
    let raw = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(png)
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .output()
        .unwrap();
    assert!(raw.status.success(), "{}", png.display());
    ((size[0], size[1]), raw.stdout)
}

#[test]
#[ignore = "needs ffmpeg; run `just test-build`"]
fn the_grid_is_a_picture_and_a_clip_to_measure_an_app_with() {
    flow::through(binary);
    let work = tempfile::tempdir().unwrap();
    let said = ok_in(work.path(), &["platforms", "--grid", "grid"]);
    assert!(
        said.starts_with("grid/grid-1080x1920.png: 1080x1920"),
        "{said}"
    );
    let picture = image_of(&work.path().join("grid/grid-1080x1920.png"));
    assert_eq!(picture.0, (1080, 1920));
    let probe = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries"])
        .args(["stream=codec_name,width,height,nb_frames", "-of", "csv=p=0"])
        .arg(work.path().join("grid/grid-1080x1920.mp4"))
        .output()
        .unwrap();
    let streams = String::from_utf8_lossy(&probe.stdout);
    let streams: Vec<&str> = streams.lines().collect();
    // 15 s at 30 fps, and a sound track for apps that want one.
    assert_eq!(streams[0], "h264,1080,1920,450", "{streams:?}");
    assert!(streams[1].starts_with("aac,"), "{streams:?}");
    // Nothing but the two files is left.
    let mut left: Vec<String> = fs::read_dir(work.path().join("grid"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(left, ["grid-1080x1920.mp4", "grid-1080x1920.png"]);
}

#[test]
#[ignore = "needs Piper and its voice, Chromium, ffmpeg and unshare; run `just test-build`"]
fn a_new_project_drafts_as_it_is() {
    flow::through(binary);
    // P2-VIDNI-08: `vidni new demo && vidni draft demo` renders with no edits.
    let work = tempfile::tempdir().unwrap();
    ok_in(work.path(), &["new", "demo"]);
    let drafted = ok_in(work.path(), &["draft", "demo"]);
    // Its page is captured once for each of its two lines' highlights.
    assert!(
        drafted.contains("demo/vidni.toml: 2 captures taken\n"),
        "{drafted}"
    );
    for cut in [
        "demo/build/draft/long.mp4: ",
        "demo/build/draft/vertical.mp4: ",
    ] {
        assert!(drafted.contains(cut), "{cut}:\n{drafted}");
    }
    for file in ["long.mp4", "long.en.srt", "vertical.mp4"] {
        assert!(
            work.path().join("demo/build/draft").join(file).is_file(),
            "{file}"
        );
    }
    // P6-VIDNI-02: each cut has a review frame for its one section, for
    // each platform it is made for, and nothing it draws is under an app.
    assert!(!drafted.contains("warning"), "{drafted}");
    let review = work.path().join("demo/build/draft/review");
    for frame in [
        "long/youtube/00-intro.png",
        "vertical/youtube-shorts/00-intro.png",
        "vertical/instagram-reels/00-intro.png",
        "vertical/whatsapp-status/00-intro.png",
    ] {
        assert!(review.join(frame).is_file(), "{frame}");
    }
    // Shorts' app covers the frame's edges and WhatsApp's none, so the
    // two frames differ, and only at the edges.
    let png = |frame: &str| image_of(&review.join(frame));
    let (shorts, plain) = (
        png("vertical/youtube-shorts/00-intro.png"),
        png("vertical/whatsapp-status/00-intro.png"),
    );
    assert_eq!(shorts.0, (1080, 1920));
    let pixel = |image: &((u32, u32), Vec<u8>), x: usize, y: usize| {
        let at = (y * 1080 + x) * 3;
        image.1[at..at + 3].to_vec()
    };
    assert_ne!(pixel(&shorts, 540, 100), pixel(&plain, 540, 100));
    assert_ne!(pixel(&shorts, 540, 1600), pixel(&plain, 540, 1600));
    for (x, y) in [(100, 300), (540, 700), (880, 1240)] {
        assert_eq!(pixel(&shorts, x, y), pixel(&plain, x, y), "({x}, {y})");
    }

    // Its sheet now has the draft voice's pace for each line.
    let sheet = ok_in(work.path(), &["plan", "demo"]);
    assert!(
        sheet.contains(" in the draft voice, without the pauses\n"),
        "{sheet}"
    );

    // P2-VIDNI-09: a second draft with nothing changed renders nothing.
    let started = Instant::now();
    let again = ok_in(work.path(), &["draft", "demo"]);
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(again.contains("2 from the cache"), "{again}");
    assert!(
        again.contains("demo/vidni.toml: every capture is taken\n"),
        "{again}"
    );
    // Its page is a file of the project's: once that changes, the stills
    // are taken again, and the cuts that show them rendered.
    let page = work.path().join("demo/page.html");
    let text = fs::read_to_string(&page).unwrap();
    fs::write(&page, text.replace("<h1>Demo</h1>", "<h1>A demo</h1>")).unwrap();
    let before = fs::read(work.path().join("demo/build/draft/long.mp4")).unwrap();
    let redrafted = ok_in(work.path(), &["draft", "demo"]);
    assert!(
        redrafted.contains("demo/vidni.toml: 2 captures taken\n"),
        "{redrafted}"
    );
    assert_ne!(
        fs::read(work.path().join("demo/build/draft/long.mp4")).unwrap(),
        before
    );

    // And it needs no network: a second new project, from an outline,
    // drafts in a namespace that has none.
    fs::write(
        work.path().join("outline.md"),
        "# A tour\n\nWelcome to the tour.\n\n## The end\n\nThat was all of it.\n",
    )
    .unwrap();
    ok_in(work.path(), &["new", "tour", "--from", "outline.md"]);
    let offline = ok_in(work.path(), &["draft", "tour", "--offline"]);
    assert!(offline.contains("tour/build/draft/long.mp4: "), "{offline}");
}

/// A made-up YouTube on this machine: it answers as many requests as it
/// is told to, each as YouTube would, and hands over each request's first line, with the SHA-256
/// of what came with it.
fn made_up_youtube(replies: usize) -> (String, std::sync::mpsc::Receiver<(String, String)>) {
    unsteady_youtube(replies, &[])
}

/// As [`made_up_youtube`], but the requests numbered in `failing` are
/// answered with an error.
fn unsteady_youtube(
    replies: usize,
    failing: &'static [usize],
) -> (String, std::sync::mpsc::Receiver<(String, String)>) {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let session = format!("{base}/upload/session/1");
    let (seen, requests) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for n in 0..replies {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut request = Vec::new();
            let mut block = [0u8; 65536];
            let (mut head_end, mut length) = (None, 0usize);
            loop {
                let got = stream.read(&mut block).unwrap_or(0);
                if got == 0 {
                    break;
                }
                request.extend_from_slice(&block[..got]);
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
            let first = String::from_utf8_lossy(&request);
            let _ = seen.send((
                format!(
                    "{} ({} bytes)",
                    first.lines().next().unwrap_or_default(),
                    length
                ),
                vidni_core::capture::sha256_hex(&request[head_end.unwrap_or_default()..]),
            ));
            let asked = first.lines().next().unwrap_or_default();
            let is = |start: &str| asked.starts_with(start);
            let (headers, body) = if is("POST /token") {
                (String::new(), r#"{"access_token":"t"}"#)
            } else if is("GET /youtube/v3/channels") {
                (
                    String::new(),
                    r#"{"items":[{"id":"ch","snippet":{"title":"Channel"}}]}"#,
                )
            } else if is("POST /upload/youtube/v3/videos") {
                (format!("Location: {session}\r\n"), "")
            } else if is("PUT /upload/session/1") {
                (String::new(), r#"{"id":"vid123"}"#)
            } else if is("GET /youtube/v3/videos") {
                (
                    String::new(),
                    r#"{"items":[{"id":"vid123","snippet":{"channelId":"ch"},"status":{"privacyStatus":"private","uploadStatus":"processed"}}]}"#,
                )
            } else if is("GET /youtube/v3/captions") {
                (String::new(), r#"{"items":[]}"#)
            } else if is("POST /upload/youtube/v3/captions") {
                (String::new(), r#"{"snippet":{"status":"serving"}}"#)
            } else {
                (String::new(), "{}")
            };
            let status = if failing.contains(&n) {
                "503 Service Unavailable"
            } else {
                "200 OK"
            };
            let reply = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\n{headers}Connection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (base, requests)
}

/// The flow's project in a folder of `work`, from draft to the final build
/// of its long cut, with a quiet second as the room it was recorded in.
fn finally_built(work: &Path) -> PathBuf {
    let dir = work.join("video");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("vidni.toml"), PROJECT).unwrap();
    fs::write(dir.join("card.html"), CARD).unwrap();
    flow::ok(&dir, &["draft"]);
    flow::ok(&dir, &["ratify"]);
    flow::record(&dir);
    let project = vidni_core::validate::check(PROJECT, Some(&dir)).unwrap();
    let take = &takes::status(&project, &dir)[0].path;
    let spec = hound::WavReader::open(take).unwrap().spec();
    let room = dir.join(takes::ROOM);
    fs::create_dir_all(room.parent().unwrap()).unwrap();
    let mut room = hound::WavWriter::create(room, spec).unwrap();
    for n in 0..spec.sample_rate {
        room.write_sample((n * 7919 % 41) as i16 - 20).unwrap();
    }
    room.finalize().unwrap();
    flow::ok(&dir, &["final", "--cut", "long"]);
    dir
}

/// The person's credentials, made up: outside the project, and theirs alone.
fn credentials(work: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let secret = work.join("youtube.json");
    fs::write(
        &secret,
        r#"{"client_id":"c","client_secret":"s","refresh_token":"r","test_only":true,"account":{"channel":{"id":"ch","title":"Channel"}}}"#,
    )
    .unwrap();
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o600)).unwrap();
    secret
}

/// Runs `vidni upload` on the project in `dir`, with what the person
/// types and what is `more` in its environment.
fn upload_from(
    (dir, secret): (&Path, &Path),
    args: &[&str],
    typed: &str,
    api: &str,
    more: &[(&str, &str)],
) -> (Option<i32>, String, String) {
    use std::io::Write;
    let mut command = Command::new(env!("CARGO_BIN_EXE_vidni"));
    command
        .arg("upload")
        .arg(dir)
        .args(["--made-for-kids", "false"])
        .args(args)
        .env("VIDNI_YOUTUBE", secret)
        .env("VIDNI_YOUTUBE_API", api)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    for (name, value) in more {
        command.env(name, value);
    }
    let mut child = command.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(typed.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Nobody listens here: what is sent to it would fail.
const NOBODY: &str = "http://127.0.0.1:9";

#[test]
#[ignore = "needs Piper and its voice, Chromium and ffmpeg; run `just test-build`"]
fn a_finished_video_is_what_gets_uploaded() {
    flow::through(binary);
    let work = tempfile::tempdir().unwrap();
    let dir = &finally_built(work.path());
    let secret = credentials(work.path());
    let upload =
        |args: &[&str], typed: &str, api: &str| upload_from((dir, &secret), args, typed, api, &[]);
    // Another tool's work on the final build: here, the build twice over.
    let finished = work.path().join("with a song.mp4");
    let made = Command::new("ffmpeg")
        .args(["-v", "error", "-stream_loop", "1", "-i"])
        .arg(dir.join("out/long.mp4"))
        .args(["-c", "copy"])
        .arg(&finished)
        .status()
        .unwrap();
    assert!(made.success());
    let sha256 = vidni_core::release::file_hash(&finished).unwrap();
    let approve = [
        "approve",
        "--cut",
        "long",
        "--finished",
        finished.to_str().unwrap(),
    ];
    let approved = flow::ok(dir, &approve);
    for said in [
        "long: approved as long-r1, on ",
        &format!("  finished        {sha256}  long.finished.mp4, "),
        "/out/youtube/long: the upload for youtube, with its metadata.md\n",
    ] {
        assert!(approved.contains(said), "{said}: {approved}");
    }
    let mut exported: Vec<String> = fs::read_dir(dir.join("out/youtube/long"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    exported.sort();
    assert_eq!(
        exported,
        ["long.finished.mp4", "metadata.md", "thumbnail-1.png"]
    );

    // Its form asks for no caption track, and one that does is refused
    // before anything is sent.
    let (code, form, err) = upload(&["--cut", "long", "--preview"], "", NOBODY);
    assert_eq!(code, Some(0), "{err}");
    let mut form: serde_json::Value = serde_json::from_str(&form).unwrap();
    assert_eq!(form["captions"], false);
    form["captions"] = true.into();
    let file = work.path().join("form.json");
    fs::write(&file, form.to_string()).unwrap();
    let with_captions = ["--cut", "long", "--form", file.to_str().unwrap()];
    let (code, _, err) = upload(&with_captions, "long-r1\n", NOBODY);
    assert_eq!(code, Some(1));
    assert!(err.contains("has no caption file"), "{err}");

    // A copy that isn't the approved video isn't uploaded. Approved again,
    // the video is put back under the release it has.
    fs::write(dir.join("out/youtube/long/long.finished.mp4"), b"another").unwrap();
    let (code, _, err) = upload(&["--cut", "long"], "long-r1\n", NOBODY);
    assert_eq!(code, Some(1));
    assert!(
        err.contains("isn't the file that was approved as long-r1"),
        "{err}"
    );
    let again = flow::ok(dir, &approve);
    assert!(
        again.starts_with("long: already approved as long-r1, on "),
        "{again}"
    );

    // What YouTube is sent is that video, byte for byte. It fails to say
    // how the video is, twice: Enter tries again, and `stop` stops.
    let (api, requests) = unsteady_youtube(8, &[4, 7]);
    let (code, out, err) = upload(&["--cut", "long"], "long-r1\n\nstop\n", &api);
    assert_eq!(code, Some(1), "{out}{err}");
    assert_eq!(
        out.matches("Press Enter to try again").count(),
        2,
        "{out}{err}"
    );
    assert!(
        err.ends_with("vidni: it isn't finished; run this again to carry on\n"),
        "{err}"
    );
    let mut sent: Vec<(String, String)> = requests.iter().take(8).collect();
    // The same command goes on with that video, and sends it no more.
    let (api, requests) = made_up_youtube(4);
    let (code, out, err) = upload(&["--cut", "long"], "long-r1\n", &api);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("Carrying on with long-r1: "), "{out}");
    sent.extend(requests.iter().take(4));
    let files = sent
        .iter()
        .filter(|(line, _)| line.starts_with("PUT /upload/"));
    assert_eq!(files.count(), 1, "{sent:?}");
    let size = fs::metadata(&finished).unwrap().len();
    assert_eq!(
        sent[3],
        (
            format!("PUT /upload/session/1 HTTP/1.1 ({size} bytes)"),
            sha256
        )
    );
    assert!(
        sent[11]
            .0
            .starts_with("POST /upload/youtube/v3/thumbnails/set?")
    );
    assert!(
        !sent.iter().any(|(line, _)| line.contains("captions")),
        "{sent:?}"
    );
}

#[test]
#[ignore = "needs Piper and its voice, Chromium, ffmpeg and curl; run `just test-build`"]
fn an_approved_release_is_uploaded_once_its_name_is_typed() {
    use std::os::unix::fs::PermissionsExt;
    flow::through(binary);
    let work = tempfile::tempdir().unwrap();
    let dir = &finally_built(work.path());
    flow::ok(dir, &["approve", "--cut", "long"]);
    let video = dir.join("out/youtube/long/long.mp4");
    let size = fs::metadata(&video).unwrap().len();
    let secret = credentials(work.path());
    let upload = |args: &[&str], typed: &str, api: &str, more: &[(&str, &str)]| {
        upload_from((dir, &secret), args, typed, api, more)
    };
    let nobody = NOBODY;

    // Anything but the release's name stops it, and nothing is sent:
    // nobody listens where it would have gone.
    for typed in ["", "\n", "stop\n", "yes\n", "long\n"] {
        let (code, out, err) = upload(&["--cut", "long"], typed, nobody, &[]);
        assert_eq!(code, Some(1), "{typed:?}: {out}{err}");
        assert!(out.contains("Ready to upload long-r1 to YouTube"), "{out}");
        assert!(out.contains("type long-r1 to upload it"), "{out}");
        assert_eq!(
            out.contains("That isn't long-r1"),
            ["yes\n", "long\n"].contains(&typed),
            "{out}"
        );
        assert_eq!(err, "vidni: nothing was uploaded\n");
    }
    assert!(!dir.join("published.json").exists());

    // The name typed, here after a slip: a token, a session, the file; and
    // the upload is recorded with its release.
    let (api, requests) = made_up_youtube(8);
    let (code, out, err) = upload(&["--cut", "long"], "The title\nlong-r1\n", &api, &[]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(
        out.contains(&format!(
            "long: long-r1 is on YouTube, private, at {api}/watch/vid123\n"
        )),
        "{out}"
    );
    let sent: Vec<String> = requests.iter().take(8).map(|(line, _)| line).collect();
    assert!(sent[0].starts_with("POST /token "), "{sent:?}");
    assert!(
        sent[2].starts_with(
            "POST /upload/youtube/v3/videos?uploadType=resumable&part=snippet,status&notifySubscribers=false "
        ),
        "{sent:?}"
    );
    assert_eq!(
        sent[3],
        format!("PUT /upload/session/1 HTTP/1.1 ({size} bytes)")
    );
    assert!(sent[1].starts_with("GET /youtube/v3/channels?"));
    assert!(sent[4].starts_with("GET /youtube/v3/videos?"));
    assert!(sent[5].starts_with("POST /upload/youtube/v3/thumbnails/set?"));
    assert!(sent[6].starts_with("GET /youtube/v3/captions?"));
    assert!(sent[7].starts_with("POST /upload/youtube/v3/captions?"));
    let listed = flow::ok(dir, &["published"]);
    assert!(
        listed.contains("long-r1") && listed.contains("/watch/vid123"),
        "{listed}"
    );
    // The same release isn't uploaded twice.
    let (code, _, err) = upload(&["--cut", "long"], "long-r1\n", nobody, &[]);
    assert_eq!(code, Some(1));
    assert!(
        err.starts_with("vidni: long-r1 is published on youtube already, at "),
        "{err}"
    );

    // What can't be uploaded is said before anything is asked.
    let refused = |args: &[&str], more: &[(&str, &str)]| {
        let (code, out, err) = upload(args, "long-r1\n", nobody, more);
        assert_eq!(code, Some(1), "{args:?}: {out}");
        assert!(!out.contains("to upload it"), "{args:?}: {out}");
        err
    };
    // A cut with no release.
    let err = refused(&["--cut", "short", "--platform", "youtube-shorts"], &[]);
    assert!(err.starts_with("vidni: cut short has no release;"), "{err}");
    // Another platform, and a visibility that isn't one.
    let err = refused(&["--cut", "long", "--platform", "linkedin"], &[]);
    assert_eq!(
        err,
        "vidni: vidni uploads to YouTube only; linkedin is uploaded by hand\n"
    );
    let err = refused(&["--cut", "long", "--privacy", "everyone"], &[]);
    assert!(err.contains("isn't a visibility"), "{err}");
    // An assistant.
    let err = refused(&["--cut", "long"], &[("VIDNI_ASSISTANT", "1")]);
    assert!(
        err.starts_with("vidni: an assistant never uploads"),
        "{err}"
    );

    // Credentials that others can read, or that are in the project, are
    // refused; so is a delivered file that isn't the approved one.
    fs::remove_file(dir.join("published.json")).unwrap();
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o644)).unwrap();
    let err = refused(&["--cut", "long"], &[]);
    assert!(
        err.contains("can be read by others on this machine"),
        "{err}"
    );
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o600)).unwrap();
    let inside = dir.join("youtube.json");
    fs::copy(&secret, &inside).unwrap();
    let err = refused(
        &["--cut", "long"],
        &[("VIDNI_YOUTUBE", inside.to_str().unwrap())],
    );
    assert!(err.contains("is inside the project"), "{err}");
    fs::remove_file(&inside).unwrap();
    let whole = fs::read(&video).unwrap();
    fs::write(&video, &whole[..whole.len() - 1]).unwrap();
    let err = refused(&["--cut", "long"], &[]);
    assert!(
        err.contains("isn't the file that was approved as long-r1"),
        "{err}"
    );
}

#[test]
#[ignore = "needs Piper and its voice, eSpeak NG, Chromium and ffmpeg; run `just test-build`"]
fn a_cut_dubbed_in_another_language_is_built_from_its_own_takes() {
    flow::through(binary);
    let work = tempfile::tempdir().unwrap();
    let dir = &work.path().join("video");
    fs::create_dir(dir).unwrap();
    // The flow's project, with each line in Tamil too, and a cut that
    // speaks it.
    let plain = vidni_core::validate::check(PROJECT, None).unwrap();
    let mut text = PROJECT.to_string();
    for (n, line) in plain.lines.iter().enumerate() {
        let show = format!("show = {:?}\n", line.show);
        assert_eq!(text.matches(&show).count(), 1, "{show}");
        let tamil = [
            "முதல் வரி இது.",
            "இரண்டாம் வரி vidni பற்றியது.",
            "மூன்றாம் வரி முடிவு.",
        ][n % 3];
        text = text.replace(&show, &format!("{show}in.ta.show = \"{tamil}\"\n"));
    }
    text.push_str("\n[[cuts]]\nid = \"tamil\"\naspect = \"16:9\"\nlanguage = \"ta\"\n");
    fs::write(dir.join("vidni.toml"), &text).unwrap();
    fs::write(dir.join("card.html"), CARD).unwrap();

    // A draft speaks each language in its own draft voice, and renders
    // each cut in the language it speaks.
    let drafted = flow::ok(dir, &["draft"]);
    assert!(
        drafted.contains("draft voice piper:en_US-joe-medium: 3 lines"),
        "{drafted}"
    );
    assert!(
        drafted.contains("draft voice espeak:ta: 3 lines"),
        "{drafted}"
    );
    assert!(dir.join("build/draft/tamil.mp4").is_file());
    let captions = fs::read_to_string(dir.join("build/draft/tamil.en.srt"))
        .or_else(|_| fs::read_to_string(dir.join("build/draft/tamil.ta.srt")))
        .unwrap();
    assert!(captions.contains("முதல் வரி இது."), "{captions}");
    assert!(!captions.contains(&plain.lines[0].show), "{captions}");
    let own = fs::read_to_string(dir.join("build/draft/long.en.srt")).unwrap();
    assert!(
        own.contains(&plain.lines[0].show) && !own.contains("முதல்"),
        "{own}"
    );
    // Both languages' seeds are in the one lock, each under its own name.
    let lock = fs::read_to_string(dir.join("voice.lock")).unwrap();
    assert!(
        lock.contains("[lines.main-1]") && lock.contains("[lines.\"main-1@ta\"]"),
        "{lock}"
    );
    // Drafted again, nothing is spoken afresh in either language.
    let again = flow::ok(dir, &["draft"]);
    assert_eq!(again.matches("0 chosen afresh").count(), 2, "{again}");

    flow::ok(dir, &["ratify"]);
    // The sheet of the dubbed cut is in its language.
    let sheet = flow::ok(dir, &["plan", "--cut", "tamil"]);
    assert!(
        sheet.contains("[ ] main-1") && sheet.contains("முதல் வரி இது."),
        "{sheet}"
    );
    // With the script's own takes only, the dubbed cut has none.
    flow::record(dir);
    flow::ok(dir, &["final", "--cut", "long"]);
    let (code, _, err) = vidni(dir, &["final", "--cut", "tamil"]);
    assert_eq!(code, Some(1));
    // (The takes that are there say other words: the script's own.)
    assert!(
        err.contains("cut tamil: 3 of its 3 lines have takes only for other words"),
        "{err}"
    );
    // Its takes are of its own words: the draft clips stand in for them.
    let project = vidni_core::validate::check(&text, Some(dir)).unwrap();
    let tamil = project.in_language("ta");
    let lock = vidni_core::voices::read_lock(dir).unwrap();
    let pack = vidni_core::voices::find(&tamil.voice.draft, None)
        .unwrap()
        .unwrap();
    for (line, take) in tamil
        .lines
        .iter()
        .zip(vidni_core::takes::status(&tamil, dir))
    {
        let clip = vidni_core::voices::drafted(dir, &lock, &pack, &tamil.voice, line).unwrap();
        fs::copy(clip, take.path).unwrap();
    }
    let listed = flow::ok(dir, &["takes", "--line", "main-1", "--language", "ta"]);
    assert!(listed.starts_with("main-1: முதல் வரி இது."), "{listed}");
    flow::ok(dir, &["final", "--cut", "tamil"]);
    flow::ok(dir, &["approve", "--cut", "long", "--cut", "tamil"]);
    let status = flow::ok(dir, &["status"]);
    assert!(
        status.contains("long   ratified; approved as long-r1"),
        "{status}"
    );
    assert!(
        status.contains("tamil  ratified; approved as tamil-r1"),
        "{status}"
    );
    assert!(dir.join("out/tamil.mp4").is_file());

    // A translation that changes regresses the dubbed cut and no other;
    // the script's own words changing regresses the others and not it.
    fs::write(
        dir.join("vidni.toml"),
        text.replace("முதல் வரி இது.", "இது முதல் வரி."),
    )
    .unwrap();
    let status = flow::ok(dir, &["status"]);
    assert!(
        status.contains("long   ratified; approved as long-r1\n"),
        "{status}"
    );
    assert!(
        status.contains("tamil  changed: line main-1 changed"),
        "{status}"
    );
    let own_words = text.replace(&plain.lines[0].show, "Other words, said in English.");
    fs::write(dir.join("vidni.toml"), own_words).unwrap();
    let status = flow::ok(dir, &["status"]);
    assert!(
        status.contains("long   changed: line main-1 changed"),
        "{status}"
    );
    assert!(
        status.contains("tamil  ratified; approved as tamil-r1\n"),
        "{status}"
    );
}
