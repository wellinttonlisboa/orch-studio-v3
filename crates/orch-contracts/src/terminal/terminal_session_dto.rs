//! Terminal session transport contract.

use orch_domain::TerminalSession;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Interactive PTY session on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalSessionDto {
    /// Session id.
    pub id: String,
    /// Tab title.
    pub title: String,
    /// Active CLI provider (`shell` or agent slug).
    pub cli_provider: String,
    /// Scope token.
    pub scope: String,
    /// Linked project id.
    pub project_id: Option<String>,
    /// Linked card id.
    pub card_id: Option<String>,
    /// Resolved working directory.
    pub working_directory: String,
    /// Lifecycle state token.
    pub state: String,
    /// Exit code when state is exited.
    pub exit_code: Option<i32>,
    /// Creation unix millis.
    pub created_at_unix_ms: i64,
    /// Legacy alias for cli_provider when not shell.
    pub agent_slug: Option<String>,
}

impl From<TerminalSession> for TerminalSessionDto {
    fn from(value: TerminalSession) -> Self {
        let cli = value.cli_provider().as_str().to_owned();
        let agent_slug =
            if cli == orch_domain::CliProviderId::SHELL { None } else { Some(cli.clone()) };
        Self {
            id: value.id().as_str().to_owned(),
            title: value.title().as_str().to_owned(),
            cli_provider: cli,
            scope: value.scope().as_str().to_owned(),
            project_id: value.project_id().map(|id| id.as_str().to_owned()),
            card_id: value.card_id().map(|id| id.as_str().to_owned()),
            working_directory: value.working_directory().as_str().to_owned(),
            state: value.status().as_str().to_owned(),
            exit_code: value.status().exit_code(),
            created_at_unix_ms: value.created_at_unix_ms(),
            agent_slug,
        }
    }
}
