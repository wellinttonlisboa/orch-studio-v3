//! [`Pipeline`].

/// How the last pipeline of a merge request is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineState {
    /// Everything went well.
    Passed,
    /// Something stopped.
    Failed,
    /// Working, or about to.
    Running,
    /// Waits for a person, or was put aside.
    Stopped,
}

/// Work that stopped a pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedJob {
    /// Its number there.
    pub id: u64,
    /// Its name.
    pub name: String,
}

/// The last pipeline of a merge request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pipeline {
    /// How it is.
    pub state: PipelineState,
    /// When it ended.
    pub finished_at_unix_ms: Option<i64>,
    /// What stopped it.
    pub failed_jobs: Vec<FailedJob>,
}

impl PipelineState {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Failed => "failed",
            Self::Running => "running",
            Self::Stopped => "stopped",
        }
    }
}
