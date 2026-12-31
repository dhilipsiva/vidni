# Publish from Vidni

Record and render whenever you have time. After watching and listening to a finished cut, approve that cut, then open **Distribution** in the desktop app. Rendering and approval stay local. Connecting to YouTube is optional. The [platform folders](platforms.md) still work for a manual upload.

This integration is tested with a local YouTube simulator. In December 2026 its maintainer also published four videos with it: two full videos and two Shorts.

## Connect one channel

1. In the [Google Cloud API Library](https://console.cloud.google.com/apis/library/youtube.googleapis.com), enable **YouTube Data API v3** in the same project as your OAuth client. Configure the consent screen and add your account as a test user if the app is in testing.
2. Create an OAuth client of type **Desktop app**. Download its JSON file to a private folder outside your projects. Do not commit or share it.
3. In **Distribution**, enter the file's local path. In the course's private Studio, use the file chooser in **Publish**. If you already saved Google's download as `~/.config/vidni/youtube.json`, leave the field empty. Choose **Connect YouTube** and follow the Google link in your system browser on this computer. Select the intended channel. The session expires after four minutes.
4. Check the channel name and ID in Vidni. Use **Refresh playlists** to fetch your playlists. The channel and the playlist must match when you submit a release.

The CLI can import the same client. The first command prints the browser link.

```sh
vidni youtube connect --client ~/Downloads/my-desktop-client.json
vidni youtube playlists
vidni youtube remember long LONG_PLAYLIST_ID
vidni youtube remember short SHORTS_PLAYLIST_ID
```

With the Google Desktop JSON already at `~/.config/vidni/youtube.json`, run `vidni youtube connect` without `--client`. The file must be readable only by you. On Linux, use `chmod 600 ~/.config/vidni/youtube.json` if needed. Vidni reads the `installed` section directly. Leave the download intact and disconnect before changing clients.

If you already configured an older upload-only client, run `vidni upload --login` to authorize the updated connection. The old owner-only JSON format with `client_id` and `client_secret` still works. Google may expire testing credentials. Reconnect with the same channel to resume a job.

### Google sign-in succeeds but the channel check fails

If Vidni shows `channels failed (HTTP 403, accessNotConfigured)` or `SERVICE_DISABLED`, open [YouTube Data API v3](https://console.cloud.google.com/apis/library/youtube.googleapis.com). Check that the selected project matches `installed.project_id` in your Desktop JSON. Click **Enable** if available. Wait a few minutes, then choose **Connect YouTube** again with the same client. Vidni saves a new connection only after YouTube confirms the channel.

If the page already shows **Manage**, confirm the project selection and check for project restrictions in Google Cloud. [Google's 403 error reference](https://developers.google.com/youtube/data/reference/rest/v3/core_errors) lists other causes, including a project pending deletion. Keep your credentials and tokens private.

## Review a release

- Open the approved cut, play the final recording and check the thumbnail. The full video uses the clean export with a separate timed caption track when available. Shorts have captions drawn into the picture. A new Short export includes a vertical cover.
- A cut that another tool finishes, with an opening or music for example, is approved with its finished video: `vidni approve --cut long --finished FILE`. That file is what is uploaded. It has no caption track, and Vidni gives it no chapters, because the cut's own are timed without what was added. Write the chapters into the description yourself, and add a caption file in YouTube Studio if you have one. [What it checks](spec.md#approving-vidni-approve)
- Edit title, description, measured chapters, tags, caption language and thumbnail. Choose the audience and check the disclosure for realistic altered or synthetic content. Subscriber notification requests start off.
- Select a playlist or leave it empty. Remembering a playlist saves its ID for `long`, `short` or `build` on this channel. You can override that choice on a single cut. To create one, set its name and privacy and perform the separate **Create** action. New playlists default to private. A public playlist can expose an unlisted video.
- Save details locally at any time before upload. Edits do not change the release, the script or the video.
- Choose private, unlisted, public or a one-time schedule. The web form uses your browser's local time zone. Desktop and CLI accept an RFC 3339 time with an explicit offset. For scheduling, choose private and supply a future time more than one minute away. YouTube schedules eligible videos that have never been published. The computer can be offline once YouTube confirms the schedule. [Scheduling rules](https://developers.google.com/youtube/data/reference/rest/v3/videos)
- Confirm the picture and listen-through, type the release name and upload. Each full video and Short has its own confirmation. Keep Vidni open until it reports the result.

The first transfer always sets the video to private. Vidni checks processing, adds the selected thumbnail, caption track and playlist entry, then applies the confirmed visibility. The [YouTube upload rules changed in November 2026](https://developers.google.com/youtube/data/revision_history). An unaudited project no longer guarantees private visibility. A Short's custom thumbnail is applied only after processing. Use [YouTube Studio for the related video](https://support.google.com/youtube/answer/14075157) once both videos are available.

## Use the CLI

Run these commands from a project or pass its path after `upload`. To manage a project outside the current folder, use `vidni youtube --project PATH status`.

```sh
vidni approve --cut long
vidni upload --cut long --preview > /tmp/long-form.json
# Edit the JSON in your editor, then save or submit that form.
vidni upload --cut long --form /tmp/long-form.json --save
vidni upload --cut long --privacy private
vidni upload --cut short
vidni youtube status
vidni youtube refresh long-r1
vidni youtube visibility long-r1 --privacy public
```

`vidni upload` shows the description and every setting, with the playlist by its name, and says what to type: the release's name, such as `long-r1`. It isn't the video's title. A slip is asked about again, and Enter alone stops with nothing uploaded. If YouTube fails partway, press Enter to try again, or stop and run the same command later: it goes on with the same video.

When it's done, Vidni prints the video's address. With a playlist, the address opens the video in it: `https://www.youtube.com/watch?v=VIDEO&list=PLAYLIST`. `published.json` keeps the same address, and `vidni youtube status` shows it. Anyone with that address can open an unlisted playlist too. For a public video, Vidni also prints pages for sharing it on X, LinkedIn and Reddit, with the link filled in. Nothing is posted until you post it.

Vidni picks `youtube` or `youtube-shorts` by what the cut is made for. `--platform` says otherwise.

Replace the example release tag with the exact tag Vidni reports. You can also use `--privacy unlisted`, `--schedule 2030-04-11T18:00:00+05:30`, or `--playlist PLAYLIST_ID`. The audience is required. If absent, the CLI prompts before the final confirmation.

```sh
vidni youtube create "Neuro-Symbolic Builds" --privacy private
vidni youtube remember build BUILD_PLAYLIST_ID
```

Creating a playlist asks for its title again and makes a live change. Recording an existing manual upload remains available with `vidni published`. The status commands manage only videos uploaded by this integration.

## Recovery and first live check

1. For your first live check, use a short approved recording that you own. Choose **private**, turn notifications off, omit playlists and verify the channel. Only the channel owner should perform this step.
2. Check the private video in YouTube Studio, including sound, processing, subtitles and thumbnail. Confirm that Vidni's receipt points to that video. Decide separately whether to change visibility.
3. A network, processing or quota error leaves a saved job. Use **Resume upload**, or run `vidni upload --cut long` again. Vidni probes a saved [resumable session](https://developers.google.com/youtube/data/guides/using_resumable_upload_protocol) or continues with the saved video ID. A retry checks existing caption and playlist entries. If the session expired, first check Studio for the video. Use `--retry --restart` only after verifying that no upload exists.
4. If the final visibility request loses its response, refresh the remote status. An upload receipt means YouTube received the video. Confirm its actual visibility before sharing it.

## Privacy and access

Vidni uses YouTube API Services. By connecting, you agree to the [YouTube Terms of Service](https://www.youtube.com/t/terms). The [Google Privacy Policy](https://policies.google.com/privacy) covers Google's handling of data. Vidni uses the [desktop OAuth flow](https://developers.google.com/identity/protocols/oauth2/native-app) with PKCE and a temporary loopback callback. The `youtube.force-ssl` permission gives broad management rights. Vidni uses it to identify your channel, read and create playlists, upload media and captions, check processing and manage visibility. It has no delete-video command.

Vidni stores imported client credentials and the refresh token in `~/.config/vidni/youtube.json` by default. When that file is the original Google download, Vidni leaves it unchanged and saves the refresh token, channel and playlist choices in `~/.config/vidni/youtube.json.d/connection.json`. Disconnecting removes that separate connection file. Vidni respects `VIDNI_YOUTUBE`, `VIDNI_CONFIG` and `XDG_CONFIG_HOME`. The sibling `youtube.json.d` directory also holds saved forms and resumable jobs. These files use owner-only permissions on Unix and are not encrypted by Vidni. Protect the account and disk. Keep them outside shared folders and Git. The project records the release and watch URL in `published.json` even before public availability. Treat the project and any exported forms as private.

Choose **Disconnect** or run `vidni youtube disconnect` to revoke the Google grant and clear saved job data and preferences. This clears unfinished session recovery. It leaves the OAuth client configuration, project records, authored copy and YouTube videos in place. You can also manage authorization in [Google security settings](https://myaccount.google.com/permissions). Review existing private or unlisted links before sharing a project.

Assistant sessions cannot connect, approve, upload or change a channel. For a personal setup use one Google API project for this client. Any broader distribution of a shared Google client needs its own consent and compliance review.
