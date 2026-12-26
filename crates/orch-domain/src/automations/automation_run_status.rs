//! [`AutomationRunStatus`].

use super::automation_error::AutomationError;

/// Outcome of an automation execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AutomationRunStatus {
    /// Action completed successfully.
    Succeeded,
    /// Action failed or doctor reported blocking checks.
    Failed,
    /// Disabled source or non-matching filters skipped execution.
    Skipped,
}

impl AutomationRunStatus {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
        }
    }

    /// Parses a persistence token.
    pub fn from_str_token(raw: &str) -> Result<Self, AutomationError> {
        match raw {
            "succeeded" => Ok(Self::Succeeded),
            "failed" => Ok(Self::Failed),
            "skipped" => Ok(Self::Skipped),
            other => Err(AutomationError::InvalidToken(other.to_owned())),
        }
    }
}
