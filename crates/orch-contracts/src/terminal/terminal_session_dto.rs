//! Terminal session transport contract.

use orch_domain::TerminalSession;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Interactive PTY session on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalSessionDto {
    /// Session id.
    pub id: String,
    /// Selected agent slug when not using the default shell.
    pub agent_slug: Option<String>,
    /// Lifecycle state token.
    pub state: String,
}

impl From<TerminalSession> for TerminalSessionDto {
    fn from(value: TerminalSession) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            agent_slug: value.agent_slug().map(|s| s.as_str().to_owned()),
            state: value.state().as_str().to_owned(),
        }
    }
}
