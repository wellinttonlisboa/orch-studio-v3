//! [`McpServerScope`] enumeration.

use crate::project::ProjectId;

/// Whether a server definition is shared or scoped to one project.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum McpServerScope {
    /// Stored in the user home config.
    Global,
    /// Stored alongside a registered project.
    Project(ProjectId),
}

impl McpServerScope {
    /// Token used in persistence layers.
    #[must_use]
    pub const fn kind_token(&self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Project(_) => "project",
        }
    }
}
