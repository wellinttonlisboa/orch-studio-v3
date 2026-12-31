//! [`PipelineStepStatus`] — how a pipeline step stands.

/// Visual state of one Stage pipeline step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PipelineStepStatus {
    /// Finished.
    Done,
    /// The card is on this step.
    Current,
    /// Not started.
    Upcoming,
    /// The last attempt failed and nothing retried it.
    Failed,
    /// A human gate that cannot start yet.
    Blocked,
}

impl PipelineStepStatus {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Current => "current",
            Self::Upcoming => "upcoming",
            Self::Failed => "failed",
            Self::Blocked => "blocked",
        }
    }

    /// Parses a stable API token.
    #[must_use]
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "done" => Some(Self::Done),
            "current" => Some(Self::Current),
            "upcoming" => Some(Self::Upcoming),
            "failed" => Some(Self::Failed),
            "blocked" => Some(Self::Blocked),
            _ => None,
        }
    }
}
