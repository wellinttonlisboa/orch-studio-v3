//! [`AgentItemState`].

/// Life of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentItemState {
    /// Still happening.
    InProgress,
    /// Done.
    Completed,
    /// It went wrong; the agent may go on.
    Failed,
    /// Refused by the permissions of the agent.
    Declined,
    /// The run ended before it did.
    Interrupted,
}

impl AgentItemState {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Declined => "declined",
            Self::Interrupted => "interrupted",
        }
    }
}
