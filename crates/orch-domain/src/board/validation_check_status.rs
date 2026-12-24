//! [`ValidationCheckStatus`] — per-item validation outcome.

/// Status of a rollout validation checklist row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ValidationCheckStatus {
    /// Not evaluated yet.
    #[default]
    Pending,
    /// Validation passed.
    Passed,
    /// Validation failed.
    Failed,
}

impl ValidationCheckStatus {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Passed => "passed",
            Self::Failed => "failed",
        }
    }

    /// Parses a wire token.
    #[must_use]
    pub fn from_str_token(token: &str) -> Option<Self> {
        match token.trim().to_ascii_lowercase().as_str() {
            "pending" => Some(Self::Pending),
            "passed" => Some(Self::Passed),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}
