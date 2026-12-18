//! All HTTP goes through a single non-redirecting client. Neither OAuth
//! responses nor resumable session URLs belong in error messages.
use crate::{Result, valid_id};
use serde_json::{Value, json};
use std::time::Duration;
use ureq::{
    Agent,
    http::{HeaderMap, Request},
};
use url::Url;

pub(crate) fn form(pairs: &[(&str, &str)]) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs.iter().copied())
        .finish()
        .replace('+', "%20")
}

pub(crate) struct Reply {
    pub status: u16,
    pub headers: HeaderMap,
    pub body: Value,
}
impl Reply {
    pub fn header(&self, key: &str) -> Option<&str> {
        self.headers.get(key)?.to_str().ok()
    }
    pub fn success(self, step: &str) -> Result<Value> {
        if (200..300).contains(&self.status) {
            return Ok(self.body);
        }
        let error = &self.body["error"];
        let disabled = error["details"].as_array().and_then(|details| {
            details.iter().find(|d| {
                d["reason"] == "SERVICE_DISABLED"
                    && d["metadata"]["service"] == "youtube.googleapis.com"
            })
        });
        let why = error["errors"][0]["reason"]
            .as_str()
            .or_else(|| error.as_str())
            .filter(|s| valid_id(s))
            .or_else(|| disabled.map(|_| "SERVICE_DISABLED"))
            .unwrap_or("request refused");
        if self.status == 403 && (why == "accessNotConfigured" || disabled.is_some()) {
            // Construct the console link locally. Never forward a server-provided
            // URL, error message or OAuth response to the UI.
            let project = disabled
                .and_then(|d| d["metadata"]["consumer"].as_str())
                .and_then(|s| s.strip_prefix("projects/"))
                .filter(|n| !n.is_empty() && n.len() <= 20 && n.bytes().all(|b| b.is_ascii_digit()))
                .map(|n| format!("?project={n}"))
                .unwrap_or_default();
            return Err(format!(
                "{step} failed (HTTP 403, {why}). Check that YouTube Data API v3 is enabled in the Google Cloud project that owns your Desktop OAuth client. After enabling it, wait a few minutes and retry in Vidni. https://console.cloud.google.com/apis/library/youtube.googleapis.com{project}"
            ));
        }
        let hint = match why {
            "invalid_grant" | "invalid_token" | "insufficientPermissions" | "authError" => {
                " Reconnect your YouTube channel."
            }
            "quotaExceeded"
            | "dailyLimitExceeded"
            | "uploadLimitExceeded"
            | "rateLimitExceeded" => " YouTube's limit was reached. Retry later.",
            _ if self.status == 401 => " Reconnect your YouTube channel.",
            _ => "",
        };
        Err(format!(
            "{step} failed (HTTP {}, {why}).{hint}",
            self.status
        ))
    }
}

/// The only alternate service is an explicitly configured loopback fixture
/// with separate dummy credentials. Production tokens cannot go to it.
pub(crate) struct Api {
    agent: Agent,
    mock: Option<String>,
    token: String,
}
impl Api {
    pub fn new(test_only: bool) -> Result<Self> {
        let mock = std::env::var("VIDNI_YOUTUBE_API")
            .ok()
            .filter(|s| !s.is_empty());
        Self::configure(mock, test_only)
    }
    pub(crate) fn configure(mock: Option<String>, test_only: bool) -> Result<Self> {
        if mock.is_some() != test_only {
            return Err("YouTube test and production credentials cannot be mixed".into());
        }
        if let Some(addr) = &mock {
            let url = Url::parse(addr).map_err(|_| "Invalid mock URL")?;
            if url.scheme() != "http"
                || url.host_str() != Some("127.0.0.1")
                || url.origin().ascii_serialization() != *addr
            {
                return Err("Only a loopback test service is allowed".into());
            }
        }
        let agent = Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .timeout_global(Some(Duration::from_secs(180)))
            .timeout_connect(Some(Duration::from_secs(15)))
            .proxy(None)
            .build()
            .into();
        Ok(Self {
            agent,
            mock,
            token: String::new(),
        })
    }
    pub fn auth(&self) -> String {
        self.mock
            .as_ref()
            .map(|m| format!("{m}/auth"))
            .unwrap_or_else(|| "https://accounts.google.com/o/oauth2/v2/auth".into())
    }
    pub fn watch(&self, id: &str) -> String {
        self.mock
            .as_ref()
            .map(|m| format!("{m}/watch/{id}"))
            .unwrap_or_else(|| format!("https://youtu.be/{id}"))
    }
    pub fn session(&self, address: &str) -> Result<()> {
        let uri = Url::parse(address).map_err(|_| "Invalid YouTube upload session")?;
        let origin = uri.origin().ascii_serialization();
        let safe = match &self.mock {
            Some(base) => origin == *base,
            None => matches!(
                origin.as_str(),
                "https://www.googleapis.com"
                    | "https://youtube.googleapis.com"
                    | "https://upload.youtube.com"
                    | "https://upload.googleapis.com"
            ),
        };
        if !safe
            || !uri.username().is_empty()
            || uri.password().is_some()
            || uri.fragment().is_some()
            || uri.as_str() != address
        {
            return Err("Unexpected upload destination. No video was sent.".into());
        }
        Ok(())
    }
    fn send(&self, req: ureq::http::request::Builder, bytes: &[u8]) -> Result<Reply> {
        let req = req.body(bytes).map_err(|_| "Invalid YouTube request")?;
        let mut res = self
            .agent
            .run(req)
            .map_err(|_| "Network error contacting YouTube. Check the connection and retry.")?;
        let status = res.status().as_u16();
        let data = res
            .body_mut()
            .with_config()
            .limit(4 * 1024 * 1024)
            .read_to_vec()
            .map_err(|_| "Interrupted YouTube response. Retry to reconcile the result.")?;
        let body = serde_json::from_slice(&data).unwrap_or(Value::Null);
        Ok(Reply {
            status,
            headers: res.into_parts().0.headers,
            body,
        })
    }
    pub fn oauth(&mut self, endpoint: &str, pairs: &[(&str, &str)]) -> Result<Value> {
        let base = self
            .mock
            .as_deref()
            .unwrap_or("https://oauth2.googleapis.com");
        let req = Request::post(format!("{base}/{endpoint}"))
            .header("content-type", "application/x-www-form-urlencoded");
        let res = self
            .send(req, form(pairs).as_bytes())?
            .success("YouTube authorization")?;
        if endpoint == "token" {
            self.token = res["access_token"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or("Google returned no access token")?
                .to_owned();
            if let Some(scopes) = res["scope"].as_str()
                && !scopes.split_ascii_whitespace().any(|s| s == crate::SCOPE)
            {
                return Err(
                    "Reconnect your YouTube channel to grant the required permissions".into(),
                );
            }
        }
        Ok(res)
    }
    pub fn request(
        &self,
        method: &str,
        target: &str,
        headers: &[(&str, &str)],
        data: &[u8],
    ) -> Result<Reply> {
        let url = if target.starts_with('/') {
            let base = self
                .mock
                .as_deref()
                .unwrap_or("https://youtube.googleapis.com");
            format!("{base}{target}")
        } else {
            self.session(target)?;
            target.to_owned()
        };
        let mut req = Request::builder()
            .method(method)
            .uri(url)
            .header("authorization", format!("Bearer {}", self.token));
        if method != "GET" {
            req = req.header("content-length", data.len())
        }
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        self.send(req, data)
    }
    pub fn get(&self, resource: &str, params: &[(&str, &str)]) -> Result<Value> {
        let target = format!("/youtube/v3/{resource}?{}", form(params));
        self.request("GET", &target, &[], b"")?.success(resource)
    }
    pub fn change(&self, method: &str, target: &str, data: Value) -> Result<Value> {
        let route = format!("/youtube/v3/{target}");
        self.request(
            method,
            &route,
            &[("content-type", "application/json; charset=utf-8")],
            data.to_string().as_bytes(),
        )?
        .success(target)
    }
    pub fn list(&self, resource: &str, params: &[(&str, &str)]) -> Result<Vec<Value>> {
        let mut items = Vec::new();
        let mut page = String::new();
        loop {
            let mut pairs = params.to_vec();
            if !page.is_empty() {
                pairs.push(("pageToken", &page));
            }
            let mut body = self.get(resource, &pairs)?;
            items.append(
                body["items"]
                    .as_array_mut()
                    .ok_or("Invalid YouTube list response")?,
            );
            let Some(next) = body["nextPageToken"].as_str().filter(|v| !v.is_empty()) else {
                return Ok(items);
            };
            if page == next {
                return Err("Invalid YouTube page token".into());
            }
            page = next.to_string();
        }
    }
    pub fn playlist_add(&self, id: &str, video: &str) -> Result<()> {
        let items = self.list(
            "playlistItems",
            &[("part", "id"), ("playlistId", id), ("videoId", video)],
        )?;
        if items.is_empty() {
            self.change("POST","playlistItems?part=snippet",json!({"snippet":{"playlistId":id,"resourceId":{"kind":"youtube#video","videoId":video}}}))?;
        }
        Ok(())
    }
}
