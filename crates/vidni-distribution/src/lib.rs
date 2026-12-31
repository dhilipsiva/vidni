//! Distribution of approved Vidni releases. No renderer depends on this crate.
//! Only an explicit owner action makes a network request.
mod account;
mod api;
mod delivery;
mod package;
mod store;
mod youtube;

pub use account::{
    Account, Channel, Playlist, account, connect, create_playlist, disconnect, playlists, remember,
};
pub use delivery::{Publication, Submission, deliver, refresh, set_visibility, share};
pub use package::{Companion, Form, Package, Visibility, platform, prepare, save};
use std::path::Path;

pub type Result<T> = std::result::Result<T, String>;

/// This is shown in the same view as the irreversible action.
pub const NOTICE: &str = "By clicking 'upload,' you certify that the content you are uploading complies with the YouTube Terms of Service (including the YouTube Community Guidelines) at https://www.youtube.com/t/terms. Please be sure not to violate others' copyright or privacy rights.";
pub const SCOPE: &str = "https://www.googleapis.com/auth/youtube.force-ssl";
pub const CONSENT: &str = "Vidni uses YouTube API Services to verify your channel, manage playlists, upload video and captions and change visibility. This requires broad YouTube management access. By connecting you agree to the YouTube Terms of Service (https://www.youtube.com/t/terms). Google privacy policy: https://policies.google.com/privacy. Disconnect to revoke access. https://myaccount.google.com/permissions";

#[derive(Clone, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    Authorize { url: String, redirect: String },
    Status { message: String },
}

type Report<'a> = &'a mut dyn FnMut(Event);

fn owner() -> Result<()> {
    if std::env::var_os("VIDNI_ASSISTANT").is_some_and(|s| !s.is_empty()) {
        return Err("an assistant never uploads or manages a YouTube account".into());
    }
    Ok(())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 180
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn io(error: std::io::Error) -> String {
    error.to_string()
}

fn digest<T: serde::Serialize>(value: &T) -> Result<String> {
    Ok(vidni_core::capture::sha256_hex(
        &serde_json::to_vec(value).map_err(|e| e.to_string())?,
    ))
}

pub fn history(dir: &Path) -> Result<Vec<Publication>> {
    owner()?;
    store::Store::new(dir)?.history()
}
