//! [`CardStatus`] enumeration.

/// Lifecycle status of an orchestration card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardStatus {
    /// Not started.
    Backlog,
    /// Actively running.
    InProgress,
    /// Validated in homologation / staging before release.
    Staging,
    /// Waiting on external input.
    Blocked,
    /// Completed.
    Done,
}

impl CardStatus {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::InProgress => "in_progress",
            Self::Staging => "staging",
            Self::Blocked => "blocked",
            Self::Done => "done",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "backlog" => Some(Self::Backlog),
            "in_progress" => Some(Self::InProgress),
            "staging" => Some(Self::Staging),
            "blocked" => Some(Self::Blocked),
            "done" => Some(Self::Done),
            _ => None,
        }
    }
}
