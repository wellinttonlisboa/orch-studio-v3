//! [`SprintScope`] value object.

use crate::project::ProjectId;

/// Where a sprint is stored and listed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SprintScope {
    /// Sprint scoped to one registered project.
    Project(ProjectId),
    /// Workspace-wide sprint (config dir).
    Global,
}

impl SprintScope {
    /// Stable API token for the scope kind plus project id when applicable.
    #[must_use]
    pub fn as_str_token(&self) -> &str {
        match self {
            Self::Global => "global",
            Self::Project(_) => "project",
        }
    }
}
