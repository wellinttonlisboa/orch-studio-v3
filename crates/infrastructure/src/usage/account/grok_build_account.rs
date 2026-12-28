//! [`GrokBuildAccount`].

use std::error::Error as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use application::agent::ports::InstalledAgentsStore;
use application::shared::ports::PortError;
use reqwest::header::{AUTHORIZATION, HeaderValue};
use reqwest::redirect::Policy;
use reqwest::{Client, StatusCode};
use serde_json::Value;
use thiserror::Error;

use super::cli_login::{CliLogin, renew};

/// Slug of Grok Build, from when it was the CLI of Cursor.
pub const PROVIDER: &str = "cursor_cli";
const PUBLIC: &str = "https://api2.cursor.sh";
const LIMIT: Duration = Duration::from_secs(30);

/// Why the account did not answer.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AccountError {
    /// Nobody is signed in to the CLI, or the login is not good anymore.
    #[error("nobody is signed in")]
    SignedOut,
    /// Everything else. It never has the login in it.
    #[error("{0}")]
    Failed(String),
}

/// The account that Grok Build is signed in to. Only its own CLI documents these questions, by
/// asking them: they may change with a version of it.
#[derive(Clone)]
pub struct GrokBuildAccount {
    client: Client,
    place: String,
    login: CliLogin,
    agents: Arc<dyn InstalledAgentsStore>,
}

impl GrokBuildAccount {
    /// Uses the login of the CLI on this computer.
    pub fn of_this_computer(agents: Arc<dyn InstalledAgentsStore>) -> Result<Self, PortError> {
        Self::at(PUBLIC, CliLogin::of_this_computer(), agents)
    }

    /// Asks another address.
    pub fn at(
        place: &str,
        login: CliLogin,
        agents: Arc<dyn InstalledAgentsStore>,
    ) -> Result<Self, PortError> {
        // Following a redirect would send the login wherever the answer says.
        let client = Client::builder()
            .timeout(LIMIT)
            .redirect(Policy::none())
            .user_agent("code-studio")
            .build()
            .map_err(|error| PortError::Io(error.to_string()))?;
        Ok(Self { client, place: place.to_owned(), login, agents })
    }

    /// The program of the CLI. None when it is not installed.
    pub(crate) async fn program(&self) -> Option<PathBuf> {
        let installed = self.agents.list_installed().await.ok()?;
        let own = installed.agents().iter().find(|own| own.kind().slug().as_str() == PROVIDER)?;
        own.executable_path().map(PathBuf::from)
    }

    /// Asks one thing. A login that is too old is renewed by the CLI, once.
    pub(crate) async fn ask(&self, question: &str, body: &Value) -> Result<Value, AccountError> {
        let token = self.login.token().await.ok_or(AccountError::SignedOut)?;
        match self.send(question, body, &token).await {
            Err(AccountError::SignedOut) => {}
            answer => return answer,
        }
        let program = self.program().await.ok_or(AccountError::SignedOut)?;
        renew(&program).await;
        let renewed = self.login.token().await.filter(|own| *own != token);
        self.send(question, body, &renewed.ok_or(AccountError::SignedOut)?).await
    }

    async fn send(&self, question: &str, body: &Value, token: &str) -> Result<Value, AccountError> {
        let mut login = HeaderValue::from_str(&format!("Bearer {token}"))
            .map_err(|_| AccountError::SignedOut)?;
        login.set_sensitive(true);
        let address = format!("{}/aiserver.v1.DashboardService/{question}", self.place);
        let request = self.client.post(address).header(AUTHORIZATION, login);
        let request = request.header("connect-protocol-version", "1").json(body);
        let failed = |error: reqwest::Error| {
            let cause = error.source().map_or_else(|| error.to_string(), ToString::to_string);
            AccountError::Failed(format!("{question}: {cause}"))
        };
        let answer = request.send().await.map_err(failed)?;
        match answer.status() {
            StatusCode::OK => answer.json().await.map_err(failed),
            StatusCode::UNAUTHORIZED => Err(AccountError::SignedOut),
            status => Err(AccountError::Failed(format!("{question}: {status}"))),
        }
    }
}
