//! Native presentation of the same owner actions used by the CLI and Studio.
use crate::{app::Project, preview::Player};
use eframe::egui::{self, Ui};
use std::{path::PathBuf, time::Duration};
use vidni_cli::upload::{
    self, Action, Answer, Worker,
    distribution::{
        self as d, Account, Event, Package, Playlist, Publication, Submission, Visibility,
    },
};
use vidni_media::compose::image::Image;

#[derive(Default)]
pub struct Panel {
    dir: PathBuf,
    worker: Worker,
    seen: u64,
    account: Account,
    history: Vec<Publication>,
    playlists: Vec<Playlist>,
    client: String,
    disconnect: bool,
    create: String,
    privacy: String,
    package: Option<Box<Package>>,
    tags: String,
    player: Option<Player>,
    images: Vec<(String, egui::TextureHandle)>,
    listened: bool,
    watched: bool,
    restart: bool,
    confirm: String,
    message: String,
    error: String,
    refresh: bool,
}
impl Panel {
    pub fn open(path: &std::path::Path) -> Self {
        let mut panel = Self {
            dir: upload::directory(path),
            privacy: "private".into(),
            ..Self::default()
        };
        panel.launch("", "", Action::Status);
        panel
    }
    pub fn busy(&self) -> bool {
        self.worker.busy()
    }
    pub fn pause(&mut self) {
        if let Some(p) = &mut self.player {
            p.pause()
        }
    }
    fn launch(&mut self, cut: &str, platform: &str, action: Action) {
        self.pause();
        let (dir, cut, platform) = (self.dir.clone(), cut.to_owned(), platform.to_owned());
        self.error.clear();
        self.message.clear();
        self.refresh = matches!(
            action,
            Action::Submit { .. } | Action::Visibility { .. } | Action::Refresh { .. }
        );
        if let Err(e) = self
            .worker
            .start(move |report| upload::perform(&dir, &cut, &platform, action, report))
        {
            self.error = e
        }
    }
    fn load(&mut self, p: Box<Package>, ctx: &egui::Context) {
        self.tags = p.form.tags.join(", ");
        self.confirm.clear();
        self.listened = false;
        self.watched = false;
        self.restart = false;
        self.player = None;
        self.images.clear();
        for name in p.thumbnails.keys() {
            if let Ok(image) = Image::load_png(&p.folder(&self.dir).join(name)) {
                let size = [image.width as usize, image.height as usize];
                let pixels = if image.channels == 3 {
                    egui::ColorImage::from_rgb(size, &image.data)
                } else {
                    egui::ColorImage::from_rgba_unmultiplied(size, &image.data)
                };
                self.images.push((
                    name.clone(),
                    ctx.load_texture(name, pixels, egui::TextureOptions::LINEAR),
                ));
            }
        }
        self.package = Some(p);
    }
    fn reload(&mut self) {
        self.history = d::history(&self.dir).unwrap_or_default();
        if let Some(p) = self.package.as_mut() {
            p.publication = self
                .history
                .iter()
                .find(|h| h.release == p.form.release)
                .cloned();
        }
        self.confirm.clear();
        self.restart = false;
    }
    fn poll(&mut self, ui: &mut Ui) -> bool {
        let job = self.worker.current();
        if job.running {
            ui.ctx().request_repaint_after(Duration::from_millis(120));
            ui.horizontal_wrapped(|ui| {
                ui.spinner();
                match job.event {
                    Some(Event::Authorize { url, .. }) => {
                        ui.hyperlink_to("Continue in your browser to sign in to YouTube", &url);
                        if ui.button("Copy sign-in link").clicked() {
                            ui.ctx().copy_text(url)
                        }
                    }
                    Some(Event::Status { message }) => {
                        ui.label(message);
                    }
                    None => {
                        ui.label("Checking the release and connection…");
                    }
                }
            });
            return true;
        }
        if self.seen == job.id {
            return false;
        }
        self.seen = job.id;
        if self.refresh {
            self.reload()
        }
        if let Some(err) = job.error {
            self.error = err
        }
        match job.answer {
            Some(Answer::Status { account, history }) => {
                self.account = account;
                self.history = history;
            }
            Some(Answer::Account(account)) => {
                self.account = account;
                self.package = None;
                self.playlists.clear();
                self.client.clear();
                self.reload()
            }
            Some(Answer::Playlists(lists)) => {
                self.playlists = lists;
                self.message = format!("{} playlists on this channel", self.playlists.len())
            }
            Some(Answer::Playlist(item)) => {
                if let Some(p) = &mut self.package {
                    p.form.playlist = item.id.clone()
                }
                self.playlists.retain(|l| l.id != item.id);
                self.playlists.push(item);
                self.create.clear();
                if let Ok(account) = d::account(&self.dir) {
                    self.account = account
                }
                self.message = "Playlist selected".into()
            }
            Some(Answer::Package(p)) => self.load(p, ui.ctx()),
            Some(Answer::Saved) => self.message = "Publishing details saved locally".into(),
            Some(Answer::Publication(item)) => {
                if let Some(p) = self.package.as_mut()
                    && p.form.release == item.release
                {
                    p.form.visibility = Visibility {
                        privacy: item.privacy.clone(),
                        publish_at: item.publish_at.clone(),
                    };
                }
                self.message = format!("{} • {}", item.release, item.stage);
            }
            None => {}
        }
        false
    }
    pub fn ui(&mut self, ui: &mut Ui, project: &Project, busy: bool) {
        ui.add_space(10.0);
        ui.heading("YouTube distribution");
        if self.poll(ui) {
            return;
        }
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
        if !self.message.is_empty() {
            ui.strong(&self.message);
        }
        if busy {
            ui.label("Wait for the current Vidni job.");
            return;
        }
        if std::env::var_os("VIDNI_ASSISTANT").is_some() {
            ui.label("Only the owner can manage distribution.");
            return;
        }
        let Some(channel) = self.account.channel.clone() else {
            ui.label(d::CONSENT);
            ui.hyperlink_to("YouTube terms", "https://www.youtube.com/t/terms");
            ui.label("Google Desktop client JSON path • leave blank to reuse your local settings");
            ui.text_edit_singleline(&mut self.client);
            if ui.button("Connect YouTube").clicked() {
                let client = if self.client.trim().is_empty() {
                    None
                } else {
                    match std::fs::read_to_string(self.client.trim()) {
                        Ok(raw) => Some(raw),
                        Err(e) => {
                            self.error = e.to_string();
                            return;
                        }
                    }
                };
                self.launch("", "", Action::Connect { client })
            }
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.strong(&channel.title);
            ui.monospace(&channel.id);
            if ui.button("Refresh playlists").clicked() {
                self.launch(
                    "",
                    "",
                    Action::Playlists {
                        channel: channel.id.clone(),
                    },
                )
            }
            if ui.button("Reconnect").clicked() {
                self.launch("", "", Action::Connect { client: None })
            }
            ui.toggle_value(&mut self.disconnect, "Disconnect…");
        });
        if self.disconnect
            && ui
                .button("Revoke access and clear saved forms and local job history")
                .clicked()
        {
            self.disconnect = false;
            self.launch("", "", Action::Disconnect);
            return;
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label("Approved final");
            for (cut, _) in &project.cuts {
                let platform = if self.dir.join("out/youtube-shorts").join(cut).is_dir() {
                    "youtube-shorts"
                } else {
                    "youtube"
                };
                if ui.button(format!("Review {cut}")).clicked() {
                    self.package = None;
                    self.launch(cut, platform, Action::Prepare)
                }
            }
        });
        if self.package.is_none() {
            ui.label("Use Cuts to approve a final recording, then select its cut here.");
        }
        if let Some(mut p) = self.package.take() {
            let action = self.editor(ui, &mut p, &channel.id);
            if let Some(action) = action {
                self.launch(&p.cut, &p.platform, action)
            }
            self.package = Some(p);
        }
        ui.separator();
        ui.heading("Project uploads");
        for item in self.history.clone() {
            ui.horizontal_wrapped(|ui| {
                ui.strong(&item.release);
                ui.label(format!(
                    "{}  {}  {}",
                    item.stage, item.uploaded, item.publish_at
                ));
                if !item.playlist.is_empty() {
                    ui.label(playlist_name(&self.playlists, &item.playlist));
                }
                if !item.video_id.is_empty() {
                    ui.hyperlink_to("Video", &item.url);
                    ui.hyperlink_to(
                        "YouTube Studio",
                        format!("https://studio.youtube.com/video/{}/edit", item.video_id),
                    );
                    if ui.button("Check status").clicked() {
                        self.launch(
                            "",
                            "",
                            Action::Refresh {
                                release: item.release,
                            },
                        )
                    }
                }
            });
            if let Some(e) = item.error {
                ui.colored_label(ui.visuals().error_fg_color, e);
            }
        }
    }
    fn editor(&mut self, ui: &mut Ui, p: &mut Package, channel: &str) -> Option<Action> {
        let folder = p.folder(&self.dir);
        let f = &mut p.form;
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            ui.heading(&f.release);
            ui.label(format!(
                "{} • {}m {:02}s",
                p.video,
                p.seconds as u64 / 60,
                p.seconds as u64 % 60
            ));
            if ui.button("Preview final").clicked() {
                let ctx = ui.ctx().clone();
                match Player::open(&folder.join(&p.video), vec![], move || {
                    ctx.request_repaint()
                }) {
                    Ok(player) => self.player = Some(player),
                    Err(e) => self.error = e,
                }
            }
        });
        if let Some(player) = self.player.as_mut() {
            player.ui(ui)
        }
        let complete = p.publication.as_ref().is_some_and(|h| h.complete);
        let retry = p.publication.is_some() && !complete;
        let expired = p
            .publication
            .as_ref()
            .and_then(|h| h.error.as_deref())
            .is_some_and(|e| e.contains("session expired"));
        if complete {
            let item = p.publication.as_ref().unwrap();
            ui.label(format!("On YouTube • {} {}", item.stage, item.publish_at));
            if p.platform == "youtube-shorts" {
                ui.label("Set the related full video in YouTube Studio.");
            }
        } else {
            ui.add_enabled_ui(!retry, |ui| {
                ui.label("Title");
                ui.add(egui::TextEdit::singleline(&mut f.title).desired_width(f32::INFINITY));
                ui.label("Description and chapters");
                ui.add(
                    egui::TextEdit::multiline(&mut f.description)
                        .desired_width(f32::INFINITY)
                        .desired_rows(6),
                );
                ui.label("Tags • separate with commas");
                if ui
                    .add(egui::TextEdit::singleline(&mut self.tags).desired_width(f32::INFINITY))
                    .changed()
                {
                    f.tags = self
                        .tags
                        .split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .collect()
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label("Thumbnail");
                    ui.radio_value(&mut f.thumbnail, String::new(), "YouTube default");
                    for (name, texture) in &self.images {
                        let size = texture.size_vec2() * (145.0 / texture.size_vec2().max_elem());
                        ui.vertical(|ui| {
                            ui.image((texture.id(), size));
                            ui.radio_value(&mut f.thumbnail, name.clone(), name);
                        });
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    // A finished video has no caption file to upload.
                    ui.add_enabled(
                        !p.subtitle.is_empty(),
                        egui::Checkbox::new(&mut f.captions, "Upload timed captions"),
                    );
                    ui.add(egui::TextEdit::singleline(&mut f.language).desired_width(80.0));
                    ui.label("Audience");
                    ui.radio_value(&mut f.audience, Some(false), "Not made for kids");
                    ui.radio_value(&mut f.audience, Some(true), "Made for kids");
                });
                ui.checkbox(
                    &mut f.altered,
                    "Contains realistic altered or synthetic content",
                );
                ui.checkbox(&mut f.notify, "Notify subscribers");
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("Playlist • {}", p.group));
                    let mut lists = self.playlists.clone();
                    for l in self.account.defaults.values() {
                        if !lists.iter().any(|q| q.id == l.id) {
                            lists.push(l.clone())
                        }
                    }
                    egui::ComboBox::from_id_salt("yt-list")
                        .selected_text(playlist_name(&lists, &f.playlist))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut f.playlist, String::new(), "No playlist");
                            for l in lists {
                                ui.selectable_value(
                                    &mut f.playlist,
                                    l.id,
                                    format!("{} • {}", l.title, l.privacy),
                                );
                            }
                        });
                    if !f.playlist.is_empty() && ui.button("Remember for this series").clicked() {
                        action = Some(Action::Remember {
                            channel: channel.into(),
                            group: p.group.clone(),
                            id: f.playlist.clone(),
                        })
                    }
                });
                ui.collapsing("Create playlist", |ui| {
                    ui.text_edit_singleline(&mut self.create);
                    privacy(ui, &mut self.privacy);
                    if ui.button("Create on this channel").clicked() {
                        action = Some(Action::Create {
                            channel: channel.into(),
                            title: self.create.clone(),
                            privacy: self.privacy.clone(),
                        })
                    }
                });
            });
        }
        ui.separator();
        ui.strong("Visibility after processing");
        privacy(ui, &mut f.visibility.privacy);
        if f.visibility.privacy == "private" {
            ui.label("Optional one-time publication • time zone required, e.g. 2027-01-31T19:00:00+05:30");
            ui.text_edit_singleline(&mut f.visibility.publish_at);
        } else {
            f.visibility.publish_at.clear()
        }
        if !complete {
            if !retry && ui.button("Save publishing details").clicked() {
                action = Some(Action::Save { form: f.clone() })
            }
            ui.label(d::NOTICE);
            ui.checkbox(&mut self.watched, "I watched this final video");
            ui.checkbox(&mut self.listened, "I listened to the complete recording");
            if expired {
                ui.checkbox(
                    &mut self.restart,
                    "I checked Studio. The expired session did not create a video.",
                );
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Type {} to confirm", f.release));
            ui.text_edit_singleline(&mut self.confirm);
            let label = if complete {
                "Update visibility"
            } else if retry {
                "Resume upload"
            } else {
                "Upload"
            };
            let ready = self.confirm.trim() == f.release
                && (complete || self.watched && self.listened && (!expired || self.restart));
            if ui.add_enabled(ready, egui::Button::new(label)).clicked() {
                let confirm = std::mem::take(&mut self.confirm);
                action = Some(if complete {
                    Action::Visibility {
                        release: f.release.clone(),
                        choice: f.visibility.clone(),
                        confirm,
                    }
                } else {
                    Action::Submit {
                        request: Submission {
                            form: f.clone(),
                            watched: self.watched,
                            listened: self.listened,
                            confirm,
                            retry,
                            restart: self.restart,
                        },
                    }
                });
            }
        });
        action
    }
}
fn privacy(ui: &mut Ui, value: &mut String) {
    ui.horizontal(|ui| {
        for option in ["private", "unlisted", "public"] {
            ui.radio_value(value, option.to_owned(), option);
        }
    });
}
fn playlist_name(lists: &[Playlist], id: &str) -> String {
    if id.is_empty() {
        "No playlist".into()
    } else {
        lists
            .iter()
            .find(|l| l.id == id)
            .map(|l| format!("{} • {}", l.title, l.privacy))
            .unwrap_or_else(|| id.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable as _};
    #[test]
    fn distribution_shows_the_channel_and_requires_a_final_before_upload() {
        let dir = tempfile::tempdir().unwrap();
        let project = Project {
            folder: dir.path().to_owned(),
            title: "Sample".into(),
            cuts: vec![("long".into(), "draft".into())],
            problems: vec![],
        };
        let panel = Panel {
            dir: dir.path().to_owned(),
            account: Account {
                channel: Some(d::Channel {
                    id: "UC_one".into(),
                    title: "Channel One".into(),
                }),
                ..Default::default()
            },
            ..Default::default()
        };
        let mut harness = Harness::builder().with_size([1060., 820.]).build_ui_state(
            move |ui, panel: &mut Panel| panel.ui(ui, &project, false),
            panel,
        );
        harness.run();
        harness.get_by_label("Channel One");
        harness.get_by_label("Review long");
        assert!(harness.query_by_label("Upload").is_none());
    }
}
