//! [`ChildCardStatus`].

/// Progress of one child card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChildCardStatus {
    /// Waiting for the contract or an earlier wave.
    Waiting,
    /// The agent is implementing.
    Implementing,
    /// Tests are running.
    Testing,
    /// The child card finished.
    Done,
    /// The agent stopped. The worktree stays.
    Stopped,
}

impl ChildCardStatus {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Implementing => "implementing",
            Self::Testing => "testing",
            Self::Done => "done",
            Self::Stopped => "stopped",
        }
    }

    /// Parses a token.
    #[must_use]
    pub fn parse(raw: &str) -> Self {
        match raw {
            "implementing" => Self::Implementing,
            "testing" => Self::Testing,
            "done" => Self::Done,
            "stopped" => Self::Stopped,
            _ => Self::Waiting,
        }
    }
}
