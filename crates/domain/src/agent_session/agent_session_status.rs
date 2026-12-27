//! [`AgentSessionStatus`] lifecycle.

use super::error::AgentSessionError;

/// Execution state for a free-form agent session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentSessionStatus {
    /// Waiting for user input.
    Idle,
    /// Provider CLI is running.
    Running,
    /// Last turn completed successfully.
    Completed,
    /// Last turn failed.
    Failed,
    /// User stopped an in-flight turn.
    Stopped,
}

impl AgentSessionStatus {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
        }
    }

    /// Parses a persisted or wire status token.
    pub fn from_str_token(raw: &str) -> Result<Self, AgentSessionError> {
        match raw {
            "idle" => Ok(Self::Idle),
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            "stopped" => Ok(Self::Stopped),
            other => Err(AgentSessionError::InvalidStatus(other.to_owned())),
        }
    }
}
