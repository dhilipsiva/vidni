# Changelog

What changed in each release of vidni, for the people who use it. The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html): see [docs/releasing.md](docs/releasing.md) for what counts as a breaking change here.

## [Unreleased]

### Fixed

- **A cut with room tone or music counted as changed as soon as it was approved,** so `vidni upload` refused it. What is compared now is every sound the build was made from.
- **`vidni new some/path` named a flag that isn't there.** Its hint said `--parent`; it says `--in` now, which is the flag.
- **`just app-shot` took the compositor's bar and clock with the app's window.** It takes the window alone.
- **A cut that went from one picture to another of another size could stop the build** with a panic, as the first faded out under the second's framing. Each now fades under its own.
- **An overlay on a 9:16 cut laid out clear of its apps** was drawn wider than the part they leave free, and over the top of the view. It is as wide as that part now, and the picture is framed below it.

### Changed

- **`vidni upload` says what to type.** It asks for the release by its name ("type long-r1 to upload it"), asks again after a slip, and shows the settings as a list with the playlist's name, where it printed JSON. Progress stays on one line. When YouTube fails partway, Enter tries again, and the same command run later goes on without `--retry`. `--platform` is no longer needed for a Short.
- **A video's address opens it in its playlist,** when it was uploaded into one: `https://www.youtube.com/watch?v=…&list=…`, in what `vidni upload` and `vidni youtube` print and in `published.json`.
- **The AAC encoder no longer substitutes noise** (`-aac_pns 0`). On a sibilant of one narration it made a spike of up to +3.4 dBTP from sound that went in at -2.0, which QA refused and nothing in the project could change. **Every cut encodes to other bytes now:** a draft or a final build made before is built again the next time, and its T2 hashes differ. An approved release stays approved, with the files it delivered; building that cut again gives a new release.
- **A picture, a terminal session and code are shown whole.** A line with no camera used to show the middle of a picture that wasn't the cut's shape, cut off at the sides or the bottom. It now shows all of it, with the picture's own ground around it, clear of the captions and of the section's label. A draft of such a scene is framed anew.
- **What the apps cover is measured.** A grid clip was played in the Shorts, Reels and WhatsApp Status apps and read off ([docs/platforms.md](docs/platforms.md)). Reels' right edge is 11 % where it was 6 %, and WhatsApp Status has a zone: 3 % at the top and 7 % at the bottom. A cut for the default platforms is laid out as before; one for Reels or Status alone is laid out again.

- **The ground around a terminal or code is its window gone on:** the bar runs across the top of the frame and the text's ground is at its sides, where the whole surround used to be the bar's colour.
- **A section's label, or an overlay, no longer lies over a window's bar.** A framing that starts in a picture's first rows starts at its top, below the label.
- **A target of a picture, a terminal or code takes no capture again** when it is added or moved: it only frames the picture. The captures of such scenes are taken once more after this change, and a ratified cut that shows one is ratified again.

### Added

- **Pages for sharing a public video** on X, LinkedIn and Reddit are printed after an upload, with the link filled in. Nothing is posted by vidni.
- **`vidni approve --cut ID --finished FILE`** approves a cut with the video that another tool finished from it, with an opening or music for example. That file is measured, kept in `out/`, backed up, and uploaded in place of the cut's own. `release.json` is as before for a release without one.
- **`swap` on a cut** shows another scene under the same line: a short can have a narrower terminal, or an overlay with fewer parts, where the long cut has its own.
- **Sheets of every line** among a build's review frames: `lines-01.png` and on, a small frame from the end of each line with its ID.
- **`vidni plan` prints each cut's whole length,** pauses and all, once the draft voice has spoken its lines.
- **`columns = [first, last]` on a target of a terminal or code scene** narrows it to those columns, so a 9:16 cut can frame a part that reads.
- **`examples/vidni-demo`:** a walkthrough of vidni, and a short, made with vidni.
- **Two hints:** `vidni repro` says that `--draft` checks the drafts when the final cuts can't be built yet, and `vidni new some/path` says to use `--in`.
- **`tools/zones_measure.py`** reads what an app covers off a screenshot of the grid clip.

## [0.1.0] - 2026-11-14

The first release.

### Added

- **A video as one text file.** `vidni.toml` holds the script, the scenes, the cuts and how the video is published. `vidni validate` checks it and reports each problem at its line and column, `vidni fmt` lays it out, and a JSON Schema describes it to editors. `vidni new` starts a project that drafts as it is, or from a Markdown outline.
- **Drafts with no recording.** `vidni draft` speaks each line in a seeded Piper voice, captures web pages and local pages with a pinned Chromium, composes cards, pictures and captures, and renders every cut. A second draft rebuilds only what changed.
- **Several cuts from one script:** 16:9 and 9:16, with lines of their own, laid out clear of what each platform's app covers.
- **Dubbed cuts.** A cut can speak another language: each line's words in it, your takes of those words, and captions in that script's font. Tamil is the first, with Noto Sans Tamil and eSpeak NG's Tamil as its draft voice.
- **Gates.** `vidni ratify` freezes what a cut shows and says, by hash. `vidni final` builds only a ratified cut, from your takes. `vidni approve` records the build as a release that is never rewritten. `vidni status`, `vidni changes` and `vidni frozen` say where things stand.
- **Recording.** `vidni record` records takes in the terminal, one line at a time, with a meter, a trim to your words and a listening check. `vidni takes` picks another take or trims one elsewhere. Room tone fills the pauses.
- **The narration's sound.** Each take is cleaned, and the whole is levelled, compressed and limited to the loudness its platforms play at, measured as BS.1770 says. Music can play under it.
- **Captions and chapters:** SRT and VTT, a clean master and a captioned picture, captions held to what can be read, and chapters from the sections.
- **Exports per platform.** For YouTube, Shorts, Reels, WhatsApp Status, TikTok, LinkedIn and X: a folder to upload from, with the video, captions, thumbnails, `metadata.md` and `UPLOAD.md`, after the cut is held to the platform's limits. Corrections after publishing go through `[[errata]]`, `vidni published` and `vidni where`.
- **Determinism you can check.** A build records every input and tool. `vidni repro` builds a cut twice in clean environments and compares every hash; `--offline` builds with no network. Frames, sound and captions are the same bytes on any host with the pinned tools.
- **Assets out of git:** takes and captures are locked by hash, and `vidni backup`, `verify`, `restore` and `gc` look after them.
- **A desktop app,** `vidni-app`: projects, a script editor that keeps every comment, a preview player, review notes, the gates, a recording studio and an export panel. Everything it does is a `vidni` command, shown in its help.
- **Three draft voices free for any use:** `en_US-joe-medium`, and `en_US-kristin-medium` and `en_US-john-medium`, each measured for repeatability and intelligibility ([docs/voices.md](docs/voices.md)).
- **An upload to YouTube, if you ask for one.** `vidni upload` sends a cut's newest release through YouTube's Data API with your own OAuth client, after you type the release's name. It is off until you set it up, and has been run against a made-up API only.
- **A protocol for assistants.** An LLM may edit `vidni.toml` and `notes.md` and nothing else, and the gates stay a person's: with `VIDNI_ASSISTANT` set, those commands refuse and `vidni validate` fails on any other change.
- **Two ways to install on Linux:** `nix run github:dhilipsiva/vidni`, and a portable bundle whose `vidni setup` fetches the pinned tools by their SHA-256, with no root. Both draft the same bytes.
- **Scenes of many kinds:** web pages, local pages, cards from templates, pictures (PNG and SVG), a terminal session from a transcript, and code at a git commit with its syntax in colour, all under the same virtual camera.
- **Unsigned builds of the command line for macOS and Windows,** with the system's own ffmpeg and a seeded Piper from pip.
- **Themes and card templates,** with a neutral default in IBM Plex.
- **Documentation:** a quickstart, guides to recording and to platforms, the full specification, and the licences of everything vidni runs or fetches.
