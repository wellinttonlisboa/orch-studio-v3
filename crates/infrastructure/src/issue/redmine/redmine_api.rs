//! [`RedmineApi`].

use std::error::Error as _;
use std::time::Duration;

use application::issue::ports::TrackerAccess;
use application::shared::ports::PortError;
use reqwest::header::HeaderValue;
use reqwest::redirect::Policy;
use reqwest::{Client, StatusCode, Url};
use serde::de::DeserializeOwned;
use tracing::warn;

const LIMIT: Duration = Duration::from_secs(20);
const MAX_BYTES: usize = 16 * 1024 * 1024;
const KEY_HEADER: &str = "X-Redmine-API-Key";
const KEY_REFUSED: &str = "issue.key_refused";
const FORBIDDEN: &str = "issue.forbidden";
const MOVED: &str = "issue.moved";
const UNEXPECTED_ANSWER: &str = "issue.unexpected_answer";
const UNREACHABLE: &str = "issue.unreachable";

/// Asks the REST API of Redmine. It only reads.
pub(super) struct RedmineApi {
    client: Client,
}

fn refused(code: &'static str, access: &TrackerAccess) -> PortError {
    PortError::Refused { code, subject: access.address.host().to_owned() }
}

impl RedmineApi {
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

    /// Reads a page of the API, as `issues.json`.
    pub(super) async fn read<T: DeserializeOwned>(
        &self,
        access: &TrackerAccess,
        page: &str,
        query: &[(&str, String)],
    ) -> Result<T, PortError> {
        let odd = |error: String| {
            warn!(page, error, "the issue tracker answered in an unexpected way");
            refused(UNEXPECTED_ANSWER, access)
        };
        let address = Url::parse_with_params(&format!("{}/{page}", access.address), query)
            .map_err(|error| odd(error.to_string()))?;
        let mut key = HeaderValue::from_str(&access.key)
            .map_err(|_| PortError::invalid("issue.invalid_key", ""))?;
        key.set_sensitive(true);
        let answer = self.client.get(address).header(KEY_HEADER, key).send().await;
        let mut answer = answer.map_err(|error| {
            let cause = error.source().map(ToString::to_string).unwrap_or_default();
            warn!(host = access.address.host(), cause, "the issue tracker cannot be reached");
            refused(UNREACHABLE, access)
        })?;
        match answer.status() {
            StatusCode::UNAUTHORIZED => return Err(refused(KEY_REFUSED, access)),
            StatusCode::FORBIDDEN => return Err(refused(FORBIDDEN, access)),
            StatusCode::NOT_FOUND => return Err(PortError::missing("issue.not_found", "")),
            status if status.is_redirection() => return Err(refused(MOVED, access)),
            status if !status.is_success() => return Err(odd(status.to_string())),
            _ => {}
        }
        let mut body = Vec::new();
        while let Some(part) = answer.chunk().await.map_err(|error| odd(error.to_string()))? {
            body.extend_from_slice(&part);
            if body.len() > MAX_BYTES {
                return Err(odd("the answer is too long".to_owned()));
            }
        }
        serde_json::from_slice(&body).map_err(|error| odd(error.to_string()))
    }

    /// The same for what a person may not be allowed to see, or that the server does not have.
    pub(super) async fn read_if_allowed<T: DeserializeOwned + Default>(
        &self,
        access: &TrackerAccess,
        page: &str,
        query: &[(&str, String)],
    ) -> Result<T, PortError> {
        match self.read(access, page, query).await {
            Err(PortError::NotFound(_) | PortError::Refused { code: FORBIDDEN, .. }) => {
                Ok(T::default())
            }
            other => other,
        }
    }
}
