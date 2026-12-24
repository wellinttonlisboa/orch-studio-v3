//! [`ReviewVerdict`] — Gate 4 human outcome.

/// Gate 4 verdict state for guided review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReviewVerdict {
    /// Checks running or awaiting human decision.
    #[default]
    Pending,
    /// Human approved merge / rollout.
    Approved,
    /// Human requested more work.
    ChangesRequested,
}

impl ReviewVerdict {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::ChangesRequested => "changes_requested",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "pending" => Some(Self::Pending),
            "approved" => Some(Self::Approved),
            "changes_requested" => Some(Self::ChangesRequested),
            _ => None,
        }
    }
}
