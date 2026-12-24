//! [`TerminalSession`] aggregate.

use crate::board::CardId;
use crate::project::ProjectId;

use super::cli_provider_id::CliProviderId;
use super::shell_working_directory::ShellWorkingDirectory;
use super::terminal_scope::TerminalScope;
use super::terminal_session_create_params::TerminalSessionCreateParams;
use super::terminal_session_id::TerminalSessionId;
use super::terminal_session_status::TerminalSessionStatus;
use super::terminal_session_title::TerminalSessionTitle;

/// Interactive PTY session with workspace metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalSession {
    id: TerminalSessionId,
    title: TerminalSessionTitle,
    cli_provider: CliProviderId,
    scope: TerminalScope,
    project_id: Option<ProjectId>,
    card_id: Option<CardId>,
    working_directory: ShellWorkingDirectory,
    status: TerminalSessionStatus,
    created_at_unix_ms: i64,
}

impl TerminalSession {
    /// Creates a running session snapshot.
    pub fn running(params: TerminalSessionCreateParams) -> Self {
        Self {
            id: params.id,
            title: params.title,
            cli_provider: params.cli_provider,
            scope: params.scope,
            project_id: params.project_id,
            card_id: params.card_id,
            working_directory: params.working_directory,
            status: TerminalSessionStatus::Running,
            created_at_unix_ms: params.created_at_unix_ms,
        }
    }

    /// Session identifier.
    #[must_use]
    pub fn id(&self) -> &TerminalSessionId {
        &self.id
    }

    /// Tab title.
    #[must_use]
    pub fn title(&self) -> &TerminalSessionTitle {
        &self.title
    }

    /// Launched CLI provider.
    #[must_use]
    pub fn cli_provider(&self) -> &CliProviderId {
        &self.cli_provider
    }

    /// Scope.
    #[must_use]
    pub const fn scope(&self) -> TerminalScope {
        self.scope
    }

    /// Linked project when scoped.
    #[must_use]
    pub fn project_id(&self) -> Option<&ProjectId> {
        self.project_id.as_ref()
    }

    /// Linked card when scoped.
    #[must_use]
    pub fn card_id(&self) -> Option<&CardId> {
        self.card_id.as_ref()
    }

    /// Resolved working directory.
    #[must_use]
    pub fn working_directory(&self) -> &ShellWorkingDirectory {
        &self.working_directory
    }

    /// Lifecycle status.
    #[must_use]
    pub const fn status(&self) -> TerminalSessionStatus {
        self.status
    }

    /// Back-compat accessor mirroring [`Self::status`].
    #[must_use]
    pub const fn state(&self) -> TerminalSessionStatus {
        self.status
    }

    /// Creation timestamp (Unix ms).
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    /// Marks session exited.
    pub fn mark_exited(&mut self, code: i32) {
        self.status = TerminalSessionStatus::Exited { code };
    }

    /// Marks session failed.
    pub fn mark_error(&mut self) {
        self.status = TerminalSessionStatus::Error;
    }
}
