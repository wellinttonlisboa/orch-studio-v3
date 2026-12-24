//! [`AgentRunStatus`] lifecycle for live CLI runs.

/// High-level run state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentRunStatus {
    /// Not started / no process.
    Idle,
    /// Child process is running.
    Running,
    /// Finished successfully.
    Completed,
    /// Finished with error.
    Failed,
    /// Stopped by user.
    Stopped,
}

impl AgentRunStatus {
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

    /// Parses a stable token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "idle" => Some(Self::Idle),
            "running" => Some(Self::Running),
            "completed" => Some(Self::Completed),
            "failed" => Some(Self::Failed),
            "stopped" => Some(Self::Stopped),
            _ => None,
        }
    }
}
