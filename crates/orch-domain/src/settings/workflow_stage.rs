//! [`WorkflowStage`] for per-stage default agent CLI selection.

use super::error::SettingsError;

/// Kanban / flow stages that can override the default agent CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WorkflowStage {
    /// Planning stage.
    Plan,
    /// Implementation stage.
    Implement,
    /// Review stage.
    Review,
}

impl WorkflowStage {
    /// Stable API token.
    #[must_use]
    /// Returns `as_str`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Implement => "implement",
            Self::Review => "review",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Result<Self, SettingsError> {
        match raw {
            "plan" => Ok(Self::Plan),
            "implement" => Ok(Self::Implement),
            "review" => Ok(Self::Review),
            other => Err(SettingsError::InvalidWorkflowStage(other.to_owned())),
        }
    }
}
