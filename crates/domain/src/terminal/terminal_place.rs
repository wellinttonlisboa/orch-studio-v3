//! [`TerminalPlace`].

use crate::agent_session::AgentSessionId;
use crate::board::CardId;
use crate::project::ProjectId;

/// Whose folder a terminal opens in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalPlace {
    /// The home folder of the person.
    Home,
    /// The folder of a project.
    Project(ProjectId),
    /// The worktree of a card, or the project while the card has none.
    Card(ProjectId, CardId),
    /// The copy of a conversation, or the project when it has none.
    Conversation(ProjectId, AgentSessionId),
}

impl TerminalPlace {
    /// The project, when it is in one.
    #[must_use]
    pub const fn project_id(&self) -> Option<&ProjectId> {
        match self {
            Self::Home => None,
            Self::Project(id) | Self::Card(id, _) | Self::Conversation(id, _) => Some(id),
        }
    }
}
