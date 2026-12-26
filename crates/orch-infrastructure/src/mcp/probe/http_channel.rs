//! Remote servers: one POST per message, answered with JSON or an event stream.

use async_trait::async_trait;
use orch_domain::McpProbeFailure;
use reqwest::header::{ACCEPT, CONTENT_TYPE};
use reqwest::redirect::Policy;
use reqwest::{Client, Response, StatusCode};
use serde_json::Value;

use super::probe_error::ProbeError;
use super::rpc_channel::RpcChannel;
use super::rpc_reply::reply_to;

const SESSION: &str = "Mcp-Session-Id";
const PROTOCOL: &str = "MCP-Protocol-Version";

/// Longest answer read; a list of tools stays far below.
const MAX_ANSWER: usize = 8 * 1024 * 1024;

pub struct HttpChannel {
    client: Client,
    url: String,
    headers: Vec<(String, String)>,
    session: Option<String>,
    /// Version the server chose, told back in every later message.
    protocol: Option<String>,
}

impl HttpChannel {
    pub fn open(url: &str, headers: &[String]) -> Result<Self, ProbeError> {
        // Credentials are for this address: a redirect must not carry them elsewhere.
        let client = Client::builder()
            .redirect(Policy::none())
            .build()
            .map_err(|error| ProbeError::new(McpProbeFailure::Unreachable, error))?;
        let headers = headers
            .iter()
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
            .collect();
        Ok(Self { client, url: url.to_owned(), headers, session: None, protocol: None })
    }

    fn noting_protocol(&mut self, reply: Result<Value, ProbeError>) -> Result<Value, ProbeError> {
        let reply = reply?;
        if let Some(version) = reply.get("protocolVersion").and_then(Value::as_str) {
            self.protocol = Some(version.to_owned());
        }
        Ok(reply)
    }

    async fn post(&mut self, message: &Value) -> Result<Response, ProbeError> {
        let mut request = self
            .client
            .post(&self.url)
            .header(ACCEPT, "application/json, text/event-stream")
            .header(CONTENT_TYPE, "application/json")
            .body(message.to_string());
        for (name, value) in &self.headers {
            request = request.header(name, value);
        }
        if let Some(session) = &self.session {
            request = request.header(SESSION, session);
        }
        if let Some(protocol) = &self.protocol {
            request = request.header(PROTOCOL, protocol);
        }
        let response = request
            .send()
            .await
            .map_err(|error| ProbeError::new(McpProbeFailure::Unreachable, error.without_url()))?;
        if let Some(session) = response.headers().get(SESSION).and_then(|v| v.to_str().ok()) {
            self.session = Some(session.to_owned());
        }
        match response.status() {
            StatusCode::UNAUTHORIZED => Err(ProbeError::new(McpProbeFailure::NeedsSignIn, "")),
            status if status.is_success() => Ok(response),
            status => Err(ProbeError::new(McpProbeFailure::Rejected, status)),
        }
    }
}

#[async_trait]
impl RpcChannel for HttpChannel {
    async fn call(&mut self, request: &Value, id: i64) -> Result<Value, ProbeError> {
        let invalid = |detail: String| ProbeError::new(McpProbeFailure::InvalidReply, detail);
        let mut response = self.post(request).await?;
        let mut answer = Vec::new();
        // A stream may stay open after the reply, so it is read as it comes.
        while let Some(chunk) =
            response.chunk().await.map_err(|error| invalid(error.without_url().to_string()))?
        {
            answer.extend_from_slice(&chunk);
            if let Some(reply) = find_reply(&answer, id) {
                return self.noting_protocol(reply);
            }
            if answer.len() > MAX_ANSWER {
                break;
            }
        }
        // The last event of a stream may come without its line break.
        answer.push(b'\n');
        let reply = find_reply(&answer, id).unwrap_or_else(|| Err(invalid(String::new())));
        self.noting_protocol(reply)
    }

    async fn notify(&mut self, message: &Value) -> Result<(), ProbeError> {
        self.post(message).await.map(drop)
    }
}

/// Reads a whole JSON answer, or the complete events of a stream.
fn find_reply(answer: &[u8], id: i64) -> Option<Result<Value, ProbeError>> {
    if let Some(reply) = serde_json::from_slice(answer).ok().and_then(|all| reply_to(id, &all)) {
        return Some(reply);
    }
    let complete = answer.iter().rposition(|byte| *byte == b'\n')?;
    std::str::from_utf8(&answer[..complete])
        .ok()?
        .lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .filter_map(|data| serde_json::from_str(data.trim()).ok())
        .find_map(|message| reply_to(id, &message))
}
