//! [`TerminalSessionCreateParams`] for spawning a session.

use crate::board::CardId;
use crate::project::ProjectId;

use super::cli_provider_id::CliProviderId;
use super::shell_working_directory::ShellWorkingDirectory;
use super::terminal_scope::TerminalScope;
use super::terminal_session_id::TerminalSessionId;
use super::terminal_session_title::TerminalSessionTitle;

/// Inputs required to construct a running [`super::TerminalSession`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalSessionCreateParams {
    /// Session id.
    pub id: TerminalSessionId,
    /// Tab title.
    pub title: TerminalSessionTitle,
    /// CLI provider.
    pub cli_provider: CliProviderId,
    /// Scope.
    pub scope: TerminalScope,
    /// Optional project link.
    pub project_id: Option<ProjectId>,
    /// Optional card link.
    pub card_id: Option<CardId>,
    /// Resolved cwd.
    pub working_directory: ShellWorkingDirectory,
    /// Creation time from [`orch_application::shared::ports::Clock`].
    pub created_at_unix_ms: i64,
}
