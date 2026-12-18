use crate::{
    CONSENT, Event, Report, Result, SCOPE,
    api::{Api, form},
    io,
    store::{self, Store},
    valid_id,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    path::Path,
    time::{Duration, Instant},
};
use url::Url;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Channel {
    pub id: String,
    pub title: String,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Playlist {
    pub id: String,
    pub title: String,
    pub privacy: String,
}
#[derive(Default, Clone, Serialize, Deserialize, Debug)]
pub struct Account {
    pub channel: Option<Channel>,
    #[serde(default)]
    pub defaults: BTreeMap<String, Playlist>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Credentials {
    client_id: String,
    client_secret: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    pub account: Account,
    #[serde(default)]
    test_only: bool,
    #[serde(skip)]
    desktop_file: bool,
}

/// Google owns the format of a downloaded client. Only persist what Vidni adds.
#[derive(Serialize, Deserialize)]
struct Connection {
    client_id: String,
    refresh_token: String,
    account: Account,
}
impl Credentials {
    fn read(store: &Store) -> Result<Option<Self>> {
        let Some(value) = store::read::<Value>(&store.credentials)? else {
            return Ok(None);
        };
        if value.get("installed").is_none() {
            return serde_json::from_value(value).map(Some).map_err(|_| {
                format!(
                    "Expected Google Desktop app JSON or saved Vidni credentials in {}",
                    store.credentials.display()
                )
            });
        }
        let mut client = Self::desktop(&value)?;
        client.desktop_file = true;
        if let Some(saved) = store::read::<Connection>(&store.connection())? {
            if saved.client_id != client.client_id {
                return Err(format!(
                    "The saved YouTube connection belongs to another Google client. Restore the previous client at {} and disconnect before switching.",
                    store.credentials.display()
                ));
            }
            client.refresh_token = Some(saved.refresh_token);
            client.account = saved.account;
        }
        Ok(Some(client))
    }
    fn load(store: &Store) -> Result<Self> {
        Self::read(store)?.ok_or_else(|| {
            format!(
                "there are no YouTube credentials in {}. Import your Google Desktop client or see docs/upload.md",
                store.credentials.display()
            )
        })
    }
    fn desktop(value: &Value) -> Result<Self> {
        let installed = &value["installed"];
        let field = |key: &str| {
            installed[key]
                .as_str()
                .filter(|v| !v.trim().is_empty())
                .map(str::to_owned)
                .ok_or("Expected Google Desktop OAuth client JSON")
        };
        Ok(Self {
            client_id: field("client_id")?,
            client_secret: field("client_secret")?,
            refresh_token: None,
            account: Account::default(),
            test_only: false,
            desktop_file: false,
        })
    }
    fn for_connect(store: &Store, client: Option<&str>) -> Result<Self> {
        let Some(raw) = client else {
            return Self::load(store);
        };
        let value: Value = serde_json::from_str(raw)
            .map_err(|_| "Choose the Desktop app JSON file from Google Cloud")?;
        let imported = Self::desktop(&value)?;
        if let Some(existing) = Self::read(store)? {
            if existing.refresh_token.is_some() {
                return Err("Disconnect before replacing the OAuth client".into());
            }
            if existing.desktop_file {
                if existing.client_id != imported.client_id
                    || existing.client_secret != imported.client_secret
                {
                    return Err(format!(
                        "A different Google Desktop client is already in {}. Leave the selection empty to use it, or move that file before importing another.",
                        store.credentials.display()
                    ));
                }
                return Ok(existing);
            }
        }
        Ok(imported)
    }
    fn save(&self, store: &Store) -> Result<()> {
        if !self.desktop_file {
            return store::write(&store.credentials, self);
        }
        let path = store.connection();
        if let Some(token) = &self.refresh_token {
            store::write(
                &path,
                &Connection {
                    client_id: self.client_id.clone(),
                    refresh_token: token.clone(),
                    account: self.account.clone(),
                },
            )
        } else {
            match std::fs::remove_file(path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(e)),
                _ => Ok(()),
            }
        }
    }
}

pub fn account(dir: &Path) -> Result<Account> {
    let store = Store::new(dir)?;
    Ok(Credentials::read(&store)?
        .map(|c| c.account)
        .unwrap_or_default())
}

pub(crate) fn item_id(item: &Value) -> Result<String> {
    Ok(item["id"]
        .as_str()
        .filter(|s| valid_id(s))
        .ok_or("YouTube returned an invalid identifier")?
        .to_owned())
}
fn name(item: &Value) -> Result<String> {
    Ok(item["snippet"]["title"]
        .as_str()
        .ok_or("YouTube returned no title")?
        .to_string())
}
fn identify(api: &Api) -> Result<Channel> {
    let items = api.list("channels", &[("part", "snippet"), ("mine", "true")])?;
    let [ch] = items.as_slice() else {
        return Err("Select exactly one YouTube channel during sign-in".into());
    };
    Ok(Channel {
        id: item_id(ch)?,
        title: name(ch)?,
    })
}

pub(crate) fn authenticated(store: &Store, expected: &str) -> Result<(Api, Credentials)> {
    let credentials = Credentials::load(store)?;
    if credentials.account.channel.as_ref().map(|v| v.id.as_str()) != Some(expected) {
        return Err("Connect the intended YouTube channel and review this release again".into());
    }
    let mut api = Api::new(credentials.test_only)?;
    let refresh = credentials
        .refresh_token
        .as_deref()
        .ok_or("Connect YouTube first")?;
    api.oauth(
        "token",
        &[
            ("client_id", &credentials.client_id),
            ("client_secret", &credentials.client_secret),
            ("refresh_token", refresh),
            ("grant_type", "refresh_token"),
        ],
    )?;
    if identify(&api)?.id != expected {
        return Err(
            "Google returned a different YouTube channel. Reconnect before continuing.".into(),
        );
    }
    Ok((api, credentials))
}

fn nonce() -> Result<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| "Cannot obtain operating-system randomness")?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// A short-lived loopback listener, separate from the course site.
fn authorize(api: &mut Api, c: &Credentials, report: Report<'_>) -> Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(io)?;
    listener.set_nonblocking(true).map_err(io)?;
    let addr = listener.local_addr().map_err(io)?;
    let redirect = format!("http://{addr}");
    let (state, verifier) = (nonce()?, nonce()?);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let query = form(&[
        ("client_id", &c.client_id),
        ("redirect_uri", &redirect),
        ("response_type", "code"),
        ("scope", SCOPE),
        ("access_type", "offline"),
        ("prompt", "consent select_account"),
        ("code_challenge_method", "S256"),
        ("code_challenge", &challenge),
        ("state", &state),
    ]);
    report(Event::Status {
        message: CONSENT.into(),
    });
    report(Event::Authorize {
        url: format!("{}?{query}", api.auth()),
        redirect: redirect.clone(),
    });
    let start = Instant::now();
    let (mut stream, _) = loop {
        if start.elapsed() > Duration::from_secs(240) {
            return Err("Sign-in timed out. Connect again.".into());
        }
        match listener.accept() {
            Ok(s) => break s,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(60))
            }
            Err(e) => return Err(io(e)),
        }
    };
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(io)?;
    let mut request = String::new();
    BufReader::new(&stream)
        .take(8192)
        .read_line(&mut request)
        .map_err(io)?;
    let page = |ok: bool| {
        let (status, body) = if ok {
            (
                "200 OK",
                "Google sign-in succeeded. Return to Vidni to check whether your YouTube channel connected.",
            )
        } else {
            ("400 Bad Request", "Connection failed. Return to Vidni.")
        };
        format!(
            "HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}"
        )
    };
    let token = (|| {
        let path = request
            .strip_prefix("GET ")
            .and_then(|s| s.split_whitespace().next())
            .filter(|s| s.starts_with("/?"))
            .ok_or("Invalid OAuth callback")?;
        let uri = Url::parse(&format!("{redirect}{path}")).map_err(|_| "Invalid OAuth callback")?;
        let params: BTreeMap<_, _> = uri.query_pairs().collect();
        if params.get("state").map(|s| s.as_ref()) != Some(state.as_str()) {
            return Err("The sign-in state didn't match".into());
        }
        let code = params.get("code").ok_or("YouTube sign-in was cancelled")?;
        let given = api.oauth(
            "token",
            &[
                ("client_id", &c.client_id),
                ("client_secret", &c.client_secret),
                ("code", code),
                ("code_verifier", &verifier),
                ("grant_type", "authorization_code"),
                ("redirect_uri", &redirect),
            ],
        )?;
        given["refresh_token"]
            .as_str()
            .filter(|t| !t.is_empty())
            .map(str::to_string)
            .ok_or_else(|| "No offline token returned. Reconnect and allow access.".into())
    })();
    let _ = stream.write_all(page(token.is_ok()).as_bytes());
    token
}

pub fn connect(dir: &Path, client: Option<&str>, report: Report<'_>) -> Result<Account> {
    let store = Store::new(dir)?;
    let _lock = store.lock()?;
    let mut c = Credentials::for_connect(&store, client)?;
    let mut api = Api::new(c.test_only)?;
    c.refresh_token = Some(authorize(&mut api, &c, report)?);
    let channel = identify(&api)?;
    if let Some(old) = &c.account.channel
        && old.id != channel.id
    {
        return Err("The signed-in channel changed. Disconnect first to switch channels.".into());
    }
    c.account.channel = Some(channel);
    c.save(&store)?;
    Ok(c.account)
}

pub fn disconnect(dir: &Path) -> Result<()> {
    let store = Store::new(dir)?;
    let _lock = store.lock()?;
    let mut c = Credentials::load(&store)?;
    if let Some(token) = c.refresh_token.take() {
        let mut api = Api::new(c.test_only)?;
        if let Err(err) = api.oauth("revoke", &[("token", &token)])
            && !err.contains("invalid_token")
        {
            return Err(err);
        }
    }
    c.account = Account::default();
    c.save(&store)?;
    // Purge managed API data and session URLs. Leave authored project files alone.
    for entry in std::fs::read_dir(&store.root).map_err(io)? {
        let path = entry.map_err(io)?.path();
        let name = path.file_name().unwrap().to_string_lossy();
        if name.ends_with(".job.json") || name.ends_with(".form.json") {
            std::fs::remove_file(path).map_err(io)?;
        }
    }
    Ok(())
}

fn parse(item: &Value) -> Result<Playlist> {
    Ok(Playlist {
        id: item_id(item)?,
        title: name(item)?,
        privacy: item["status"]["privacyStatus"]
            .as_str()
            .unwrap_or("unknown")
            .to_string(),
    })
}

pub fn playlists(dir: &Path, channel: &str) -> Result<Vec<Playlist>> {
    let store = Store::new(dir)?;
    let (api, _) = authenticated(&store, channel)?;
    api.list(
        "playlists",
        &[
            ("part", "snippet,status"),
            ("mine", "true"),
            ("maxResults", "50"),
        ],
    )?
    .iter()
    .map(parse)
    .collect()
}

pub(crate) fn verify_playlist(api: &Api, id: &str, channel: &str) -> Result<Playlist> {
    if !valid_id(id) {
        return Err("Invalid playlist ID".into());
    }
    let items = api.list("playlists", &[("part", "snippet,status"), ("id", id)])?;
    if let [item] = items.as_slice()
        && item["snippet"]["channelId"] == channel
        && item["id"] == id
    {
        return parse(item);
    }
    Err("That playlist is missing or belongs to another channel. Select a playlist again.".into())
}

pub fn create_playlist(dir: &Path, channel: &str, title: &str, privacy: &str) -> Result<Playlist> {
    if title.trim().is_empty()
        || title.chars().count() > 150
        || !matches!(privacy, "public" | "private" | "unlisted")
    {
        return Err("Choose a playlist title and visibility".into());
    }
    let store = Store::new(dir)?;
    let _lock = store.lock()?;
    let (api, _) = authenticated(&store, channel)?;
    parse(&api.change(
        "POST",
        "playlists?part=snippet,status",
        json!({"snippet":{"title":title.trim()},"status":{"privacyStatus":privacy}}),
    )?)
}

pub fn remember(dir: &Path, channel: &str, group: &str, id: &str) -> Result<Playlist> {
    if !matches!(group, "long" | "short" | "build") {
        return Err("Choose long, short or build".into());
    }
    let store = Store::new(dir)?;
    let _lock = store.lock()?;
    let (api, mut c) = authenticated(&store, channel)?;
    let playlist = verify_playlist(&api, id, channel)?;
    c.account.defaults.insert(group.into(), playlist.clone());
    c.save(&store)?;
    Ok(playlist)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const DESKTOP: &str = r#"{"installed":{"client_id":"example","project_id":"project","auth_uri":"https://example.org/auth","client_secret":"s3cret","redirect_uris":["http://localhost"]}}"#;

    fn fixture(path: &Path) -> Store {
        let store = Store {
            credentials: path.join("youtube.json"),
            root: path.join("youtube.json.d"),
            project: path.join("project"),
            key: "fixture".into(),
        };
        store::write(
            &store.credentials,
            &serde_json::from_str::<Value>(DESKTOP).unwrap(),
        )
        .unwrap();
        store
    }

    #[test]
    fn google_download_is_usable_in_place_with_or_without_the_file_picker() {
        let dir = tempfile::tempdir().unwrap();
        let store = fixture(dir.path());
        let original = fs::read(&store.credentials).unwrap();
        assert!(
            Credentials::read(&store)
                .unwrap()
                .unwrap()
                .account
                .channel
                .is_none()
        );
        let _lock = store.lock().unwrap();
        let mut c = Credentials::for_connect(&store, Some(DESKTOP)).unwrap();
        assert_eq!(c.client_id, "example");
        assert!(!c.test_only);
        assert!(!store.connection().exists());
        c.refresh_token = Some("fixture-token".into());
        c.account.channel = Some(Channel {
            id: "mine".into(),
            title: "Channel".into(),
        });
        c.save(&store).unwrap();
        assert_eq!(fs::read(&store.credentials).unwrap(), original);
        assert!(
            !fs::read_to_string(store.connection())
                .unwrap()
                .contains("s3cret")
        );
        store.check().unwrap();
        let mut c = Credentials::for_connect(&store, None).unwrap();
        assert_eq!(c.refresh_token.as_deref(), Some("fixture-token"));
        assert_eq!(c.account.channel.as_ref().unwrap().id, "mine");
        assert!(Credentials::for_connect(&store, Some(DESKTOP)).is_err());
        c.refresh_token = None;
        c.account = Account::default();
        c.save(&store).unwrap();
        assert!(!store.connection().exists());
        assert_eq!(fs::read(&store.credentials).unwrap(), original);
        assert!(
            Credentials::for_connect(&store, None)
                .unwrap()
                .refresh_token
                .is_none()
        );
    }

    #[test]
    fn a_different_client_cannot_inherit_a_saved_connection() {
        let dir = tempfile::tempdir().unwrap();
        let store = fixture(dir.path());
        let _lock = store.lock().unwrap();
        let other = DESKTOP.replace("example", "other");
        assert!(Credentials::for_connect(&store, Some(&other)).is_err());
        let mut c = Credentials::for_connect(&store, None).unwrap();
        c.refresh_token = Some("fixture-token".into());
        c.save(&store).unwrap();
        fs::write(&store.credentials, other).unwrap();
        assert!(Credentials::load(&store).is_err());
        fs::write(
            &store.credentials,
            r#"{"installed":{"client_secret":"s3cret"}}"#,
        )
        .unwrap();
        let err = Credentials::load(&store).err().unwrap();
        assert!(err.contains("Desktop") && !err.contains("s3cret"));
    }
}
