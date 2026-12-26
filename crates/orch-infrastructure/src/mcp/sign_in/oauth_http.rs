//! [`OAuthHttp`].

use std::collections::BTreeMap;
use std::time::Duration;

use orch_application::shared::ports::PortError;
use reqwest::redirect::Policy;
use reqwest::{Client, RequestBuilder, Url};
use serde_json::Value;

const LIMIT: Duration = Duration::from_secs(20);

/// Answer of a service; the body is `Null` when it is not JSON.
pub struct OAuthReply {
    pub status: u16,
    pub challenge: String,
    pub body: Value,
}

impl OAuthReply {
    pub const fn ok(&self) -> bool {
        self.status >= 200 && self.status < 300
    }

    pub fn text(&self, key: &str) -> Option<String> {
        self.body.get(key).and_then(Value::as_str).map(str::to_owned)
    }

    /// What the service says went wrong.
    pub fn complaint(&self) -> String {
        self.text("error_description")
            .or_else(|| self.text("error"))
            .unwrap_or_else(|| self.status.to_string())
    }
}

/// Talks to authorization servers.
pub struct OAuthHttp {
    /// Reads public descriptions, which may have moved.
    reader: Client,
    /// Sends codes and tokens, which must not follow a redirect.
    sender: Client,
}

impl OAuthHttp {
    pub fn new() -> Result<Self, PortError> {
        let build = |policy| {
            Client::builder()
                .timeout(LIMIT)
                .redirect(policy)
                .build()
                .map_err(|error| PortError::Io(error.to_string()))
        };
        Ok(Self { reader: build(Policy::limited(3))?, sender: build(Policy::none())? })
    }

    pub async fn read(&self, url: &str) -> Result<OAuthReply, PortError> {
        send(self.reader.get(protected(url)?)).await
    }

    pub async fn send_json(&self, url: &str, body: &Value) -> Result<OAuthReply, PortError> {
        send(self.sender.post(protected(url)?).json(body)).await
    }

    pub async fn send_form(
        &self,
        url: &str,
        basic: Option<(&str, &str)>,
        form: &BTreeMap<&str, String>,
    ) -> Result<OAuthReply, PortError> {
        let request = self.sender.post(protected(url)?).form(form);
        send(match basic {
            Some((user, password)) => request.basic_auth(user, Some(password)),
            None => request,
        })
        .await
    }
}

/// Codes and tokens travel only over TLS, or inside this machine.
pub fn protected(url: &str) -> Result<Url, PortError> {
    Url::parse(url)
        .ok()
        .filter(|url| {
            url.scheme() == "https"
                || (url.scheme() == "http"
                    && matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]")))
        })
        .ok_or_else(|| PortError::Refused {
            code: "mcp.sign_in_not_protected",
            subject: url.to_owned(),
        })
}

async fn send(request: RequestBuilder) -> Result<OAuthReply, PortError> {
    let response =
        request.header("Accept", "application/json, text/event-stream").send().await.map_err(
            |error| PortError::Refused {
                code: "mcp.sign_in_unreachable",
                subject: error.url().and_then(Url::host_str).unwrap_or_default().to_owned(),
            },
        )?;
    let status = response.status().as_u16();
    let challenge = response
        .headers()
        .get("www-authenticate")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let is_stream = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|kind| kind.starts_with("text/event-stream"));
    // A stream may never end, and no answer read here comes as one.
    let body = if is_stream { Value::Null } else { response.json().await.unwrap_or_default() };
    Ok(OAuthReply { status, challenge, body })
}
