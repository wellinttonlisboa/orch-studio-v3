//! [`KeyCalls`].

use std::error::Error as _;
use std::time::Duration;

use application::shared::ports::PortError;
use domain::CodeHost;
use reqwest::Client;
use reqwest::header::HeaderValue;
use reqwest::redirect::Policy;
use tracing::warn;

use super::call::{Answer, Call, MAX_BYTES};

const LIMIT: Duration = Duration::from_secs(30);
const KEY_HEADER: &str = "PRIVATE-TOKEN";
const UNREACHABLE: &str = "merge_request.unreachable";
const TOO_LONG: &str = "merge_request.answer_too_long";

/// Asks the API with a key of the person.
pub(super) struct KeyCalls {
    client: Client,
}

impl KeyCalls {
    pub(super) fn new() -> Result<Self, PortError> {
        // Following a redirect would send the key wherever the answer says.
        let client = Client::builder()
            .timeout(LIMIT)
            .redirect(Policy::none())
            .user_agent("code-studio")
            .build()
            .map_err(|error| PortError::Io(error.to_string()))?;
        Ok(Self { client })
    }

    pub(super) async fn send(
        &self,
        host: &CodeHost,
        key: &str,
        call: &Call,
    ) -> Result<Answer, PortError> {
        let refused = |code| PortError::Refused { code, subject: host.name().to_owned() };
        let unreachable = |error: reqwest::Error| {
            let cause = error.source().map(ToString::to_string).unwrap_or_default();
            warn!(host = host.name(), cause, "GitLab cannot be reached");
            refused(UNREACHABLE)
        };
        let mut key = HeaderValue::from_str(key)
            .map_err(|_| PortError::invalid("merge_request.invalid_key", ""))?;
        key.set_sensitive(true);
        let request = match call {
            Call::Query(body) => self.client.post(format!("{host}/api/graphql")).json(body),
            Call::Get(page) => self.client.get(format!("{host}/api/v4/{page}")),
            Call::Post(page, body) => self.client.post(format!("{host}/api/v4/{page}")).json(body),
        };
        let mut answer = request.header(KEY_HEADER, key).send().await.map_err(unreachable)?;
        let mut body = Vec::new();
        while let Some(part) = answer.chunk().await.map_err(unreachable)? {
            body.extend_from_slice(&part);
            if body.len() > MAX_BYTES {
                return Err(refused(TOO_LONG));
            }
        }
        Ok(Answer { status: answer.status().as_u16(), body })
    }
}
