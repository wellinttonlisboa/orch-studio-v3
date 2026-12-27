//! [`StageAgentOrigin`].

/// Who decided the agent of a stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageAgentOrigin {
    /// Picked for the project.
    Project,
    /// Picked for every project.
    Global,
    /// Nobody: a profile made for the stage.
    Automatic,
}

impl StageAgentOrigin {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Global => "global",
            Self::Automatic => "automatic",
        }
    }
}
