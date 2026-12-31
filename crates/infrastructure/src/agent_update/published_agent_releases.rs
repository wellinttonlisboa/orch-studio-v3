//! [`PublishedAgentReleases`].

use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use application::agent_update::ports::{AgentReleases, KnownRelease, ReleaseQuestion};
use application::shared::ports::{Clock, PortError};
use async_trait::async_trait;
use domain::{LatestVersionSource, version_in};
use futures::future::join_all;
use reqwest::Client;
use serde_json::Value;
use tokio::process::Command;
use tokio::sync::Mutex;
use tracing::debug;

const NPM: &str = "https://registry.npmjs.org";
const HOMEBREW: &str = "https://formulae.brew.sh/api";
const LIMIT: Duration = Duration::from_secs(10);
/// Pause between tries when the CLI is still open for writing in another process.
const BUSY_PAUSE: Duration = Duration::from_millis(5);
const RECENT_MS: u64 = 60 * 60 * 1_000;
/// Without an answer it is worth to ask again sooner.
const SILENT_MS: u64 = 5 * 60 * 1_000;
/// The page of a formula of Homebrew is the largest one.
const MAX_BYTES: usize = 2 * 1024 * 1024;

/// Asks who publishes each CLI, and keeps the answers for a while.
pub struct PublishedAgentReleases {
    client: Client,
    npm: String,
    homebrew: String,
    clock: Arc<dyn Clock>,
    known: Mutex<HashMap<ReleaseQuestion, KnownRelease>>,
}

impl PublishedAgentReleases {
    /// Asks the public addresses.
    pub fn new(clock: Arc<dyn Clock>) -> Result<Self, PortError> {
        Self::at(NPM, HOMEBREW, clock)
    }

    fn at(npm: &str, homebrew: &str, clock: Arc<dyn Clock>) -> Result<Self, PortError> {
        let client = Client::builder().timeout(LIMIT).user_agent("code-studio").build();
        let client = client.map_err(|error| PortError::Io(error.to_string()))?;
        let known = Mutex::new(HashMap::new());
        Ok(Self { client, npm: npm.to_owned(), homebrew: homebrew.to_owned(), clock, known })
    }

    async fn answer(&self, question: &ReleaseQuestion) -> KnownRelease {
        let asked = match &question.source {
            LatestVersionSource::Homebrew { cask: true, name } => {
                let page = format!("{}/cask/{name}.json", self.homebrew);
                self.field(&page, "/version").await
            }
            LatestVersionSource::Homebrew { cask: false, name } => {
                let page = format!("{}/formula/{name}.json", self.homebrew);
                self.field(&page, "/versions/stable").await
            }
            LatestVersionSource::Npm(package) => {
                self.field(&format!("{}/{package}/latest", self.npm), "/version").await
            }
            LatestVersionSource::Page(page) => {
                self.read(page).await.map(|own| String::from_utf8_lossy(&own).trim().to_owned())
            }
            LatestVersionSource::Program { args, field } => {
                told_by(&question.executable, args, field).await
            }
        };
        let version = match asked {
            Ok(own) => version_in(&own).map(str::to_owned),
            Err(error) => {
                debug!(%error, ?question, "the newest version is not known");
                None
            }
        };
        KnownRelease { version, asked_at_unix_ms: self.clock.unix_millis() }
    }

    async fn field(&self, page: &str, place: &str) -> Result<String, String> {
        let page: Value =
            serde_json::from_slice(&self.read(page).await?).map_err(|e| e.to_string())?;
        let own = page.pointer(place).and_then(Value::as_str);
        own.map(str::to_owned).ok_or_else(|| "no version in the answer".to_owned())
    }

    async fn read(&self, page: &str) -> Result<Vec<u8>, String> {
        let answer = self.client.get(page).send().await.map_err(|e| e.to_string())?;
        let mut answer = answer.error_for_status().map_err(|e| e.to_string())?;
        let mut body = Vec::new();
        while let Some(part) = answer.chunk().await.map_err(|e| e.to_string())? {
            body.extend_from_slice(&part);
            if body.len() > MAX_BYTES {
                return Err("the answer is too long".to_owned());
            }
        }
        Ok(body)
    }

    fn is_recent(&self, own: &KnownRelease) -> bool {
        let limit = if own.version.is_some() { RECENT_MS } else { SILENT_MS };
        self.clock.unix_millis().saturating_sub(own.asked_at_unix_ms) < limit
    }
}

#[async_trait]
impl AgentReleases for PublishedAgentReleases {
    async fn latest(&self, questions: &[ReleaseQuestion], fresh: bool) -> Vec<KnownRelease> {
        // Whoever comes while it asks waits for the same answers.
        let mut known = self.known.lock().await;
        let asked = questions.iter().map(|question| {
            let kept = known.get(question).filter(|own| !fresh && self.is_recent(own)).cloned();
            async move {
                match kept {
                    Some(own) => own,
                    None => self.answer(question).await,
                }
            }
        });
        let answers = join_all(asked).await;
        known.extend(questions.iter().cloned().zip(answers.iter().cloned()));
        drop(known);
        answers
    }
}

/// Asks the CLI. Only the field with the version is kept: the answer may name the person.
///
/// Linux refuses to start a program that another process still has open for writing. That happens
/// when this process writes a file and a sibling thread forks before the writer closes it: the
/// child inherits the descriptor until it execs. The ask waits that moment out.
async fn told_by(program: &str, args: &[&str], field: &str) -> Result<String, String> {
    let deadline = tokio::time::Instant::now() + LIMIT;
    loop {
        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
        if left.is_zero() {
            return Err("it took too long".to_owned());
        }
        let mut asked = Command::new(program);
        asked.args(args).stdin(Stdio::null()).stderr(Stdio::null()).kill_on_drop(true);
        match tokio::time::timeout(left, asked.output()).await {
            Err(_) => return Err("it took too long".to_owned()),
            Ok(Err(error)) if error.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                tokio::time::sleep(BUSY_PAUSE.min(left)).await;
            }
            Ok(Err(error)) => return Err(error.to_string()),
            Ok(Ok(answer)) => {
                let told: Value =
                    serde_json::from_slice(&answer.stdout).map_err(|_| "it is not JSON")?;
                let version = told[field].as_str().ok_or("no version in the answer")?;
                return Ok(version.to_owned());
            }
        }
    }
}

#[cfg(test)]
#[path = "published_agent_releases_test.rs"]
mod published_agent_releases_test;
