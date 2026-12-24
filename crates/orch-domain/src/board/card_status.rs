//! [`CardStatus`] enumeration.

/// Lifecycle status of an orchestration card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardStatus {
    /// Agent is actively working the card.
    WithAgent,
    /// Waiting on human input or approval.
    WithYou,
    /// Queued / not yet started.
    Waiting,
    /// Validated in homologation / staging before release.
    Staging,
    /// Completed.
    Done,
}

impl CardStatus {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WithAgent => "with_agent",
            Self::WithYou => "with_you",
            Self::Waiting => "waiting",
            Self::Staging => "staging",
            Self::Done => "done",
        }
    }

    /// Parses a stable API token, including legacy column names.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "with_agent" | "in_progress" => Some(Self::WithAgent),
            "with_you" | "blocked" => Some(Self::WithYou),
            "waiting" | "backlog" => Some(Self::Waiting),
            "staging" => Some(Self::Staging),
            "done" => Some(Self::Done),
            _ => None,
        }
    }
}
