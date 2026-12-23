//! [`TerminalSession`] entity.

use crate::agent::AgentKindSlug;

use super::error::TerminalError;
use super::terminal_session_id::TerminalSessionId;
use super::terminal_session_state::TerminalSessionState;

/// Interactive agent shell in a project workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalSession {
    id: TerminalSessionId,
    agent_slug: Option<AgentKindSlug>,
    state: TerminalSessionState,
}

impl TerminalSession {
    /// Starts a running session.
    pub fn running(
        id: TerminalSessionId,
        agent_slug: Option<AgentKindSlug>,
    ) -> Result<Self, TerminalError> {
        Ok(Self { id, agent_slug, state: TerminalSessionState::Running })
    }

    /// Session identifier.
    #[must_use]
    pub fn id(&self) -> &TerminalSessionId {
        &self.id
    }

    /// Selected agent slug when not using the default shell.
    #[must_use]
    pub fn agent_slug(&self) -> Option<&AgentKindSlug> {
        self.agent_slug.as_ref()
    }

    /// Lifecycle state.
    #[must_use]
    pub const fn state(&self) -> TerminalSessionState {
        self.state
    }

    /// Marks the session stopped.
    pub fn stop(&mut self) {
        self.state = TerminalSessionState::Stopped;
    }
}
