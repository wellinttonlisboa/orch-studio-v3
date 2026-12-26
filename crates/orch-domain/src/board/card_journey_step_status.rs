//! [`CardJourneyStepStatus`] for journey UI state.

/// Per-step status on the nine-step card journey.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardJourneyStepStatus {
    /// Step finished.
    Completed,
    /// Current focus step.
    Active,
    /// Waiting on a human gate or external blocker.
    Blocked,
    /// Not started yet.
    Pending,
}

impl CardJourneyStepStatus {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Active => "active",
            Self::Blocked => "blocked",
            Self::Pending => "pending",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "completed" => Some(Self::Completed),
            "active" => Some(Self::Active),
            "blocked" => Some(Self::Blocked),
            "pending" => Some(Self::Pending),
            _ => None,
        }
    }
}
