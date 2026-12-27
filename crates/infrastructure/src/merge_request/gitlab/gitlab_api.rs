//! [`GitLabApi`].

use std::sync::Arc;

use application::merge_request::ports::{HostAccess, HostLogin};
use application::shared::ports::PortError;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tracing::warn;

use super::call::{Answer, Call};
use super::glab::Glab;
use super::graphql_rows::QueryAnswer;
use super::key_calls::KeyCalls;

const KEY_REFUSED: &str = "merge_request.key_refused";
const FORBIDDEN: &str = "merge_request.forbidden";
const MOVED: &str = "merge_request.moved";
const REFUSED: &str = "merge_request.refused";
const UNEXPECTED_ANSWER: &str = "merge_request.unexpected_answer";

/// Asks the API of GitLab the way the person entered.
pub(super) struct GitLabApi {
    glab: Arc<Glab>,
    keys: KeyCalls,
}

fn refused(code: &'static str, access: &HostAccess) -> PortError {
    PortError::Refused { code, subject: access.project.host.name().to_owned() }
}

fn odd(access: &HostAccess, cause: &str) -> PortError {
    warn!(host = access.project.host.name(), cause, "GitLab answered in an unexpected way");
    refused(UNEXPECTED_ANSWER, access)
}

/// Why GitLab did not take something, in its own words.
fn reason(body: &[u8]) -> Option<String> {
    fn words(own: &Value) -> Vec<String> {
        match own {
            Value::String(own) => vec![own.clone()],
            Value::Array(own) => own.iter().flat_map(words).collect(),
            Value::Object(own) => own.values().flat_map(words).collect(),
            _ => Vec::new(),
        }
    }
    let body: Value = serde_json::from_slice(body).ok()?;
    let own = words(body.get("message").or_else(|| body.get("error"))?).join(" ");
    (!own.is_empty()).then(|| own.chars().take(300).collect())
}

impl GitLabApi {
    pub(super) fn new(glab: Arc<Glab>) -> Result<Self, PortError> {
        Ok(Self { glab, keys: KeyCalls::new()? })
    }

    async fn send(&self, access: &HostAccess, call: &Call) -> Result<Vec<u8>, PortError> {
        let host = &access.project.host;
        let Answer { status, body } = match &access.login {
            HostLogin::Cli => self.glab.send(host, call).await?,
            HostLogin::Key(key) => self.keys.send(host, key, call).await?,
        };
        match status {
            200..300 => Ok(body),
            300..400 => Err(refused(MOVED, access)),
            401 => Err(refused(KEY_REFUSED, access)),
            403 => Err(refused(FORBIDDEN, access)),
            404 => Err(PortError::missing("merge_request.not_found", "")),
            400 | 409 | 422 => Err(reason(&body).map_or_else(
                || odd(access, "refused without a reason"),
                |subject| PortError::Refused { code: REFUSED, subject },
            )),
            other => Err(odd(access, &format!("status {other}"))),
        }
    }

    fn read<T: DeserializeOwned>(access: &HostAccess, body: &[u8]) -> Result<T, PortError> {
        serde_json::from_slice(body).map_err(|error| odd(access, &error.to_string()))
    }

    /// Reads a page of the REST API.
    pub(super) async fn get<T: DeserializeOwned>(
        &self,
        access: &HostAccess,
        page: String,
    ) -> Result<T, PortError> {
        Self::read(access, &self.send(access, &Call::Get(page)).await?)
    }

    /// Reads a page that is not JSON.
    pub(super) async fn text(
        &self,
        access: &HostAccess,
        page: String,
    ) -> Result<String, PortError> {
        let body = self.send(access, &Call::Get(page)).await?;
        Ok(String::from_utf8_lossy(&body).into_owned())
    }

    /// Makes something new.
    pub(super) async fn post<T: DeserializeOwned>(
        &self,
        access: &HostAccess,
        page: String,
        body: Value,
    ) -> Result<T, PortError> {
        Self::read(access, &self.send(access, &Call::Post(page, body)).await?)
    }

    /// Runs a query that `write` gives with or without the approvals that are left, which the free
    /// edition of GitLab does not know.
    pub(super) async fn query<T: DeserializeOwned>(
        &self,
        access: &HostAccess,
        write: impl Fn(bool) -> String + Send + Sync,
        variables: Value,
    ) -> Result<T, PortError> {
        for paid in [true, false] {
            let call = Call::Query(json!({ "query": write(paid), "variables": variables }));
            let answer: QueryAnswer<T> = Self::read(access, &self.send(access, &call).await?)?;
            if paid && answer.misses("approvals") {
                continue;
            }
            return match (answer.data, answer.errors.first()) {
                (Some(own), None) => Ok(own),
                (_, Some(error)) => Err(odd(access, &error.message)),
                (None, None) => Err(odd(access, "a query without data")),
            };
        }
        Err(odd(access, "no query was taken"))
    }
}
