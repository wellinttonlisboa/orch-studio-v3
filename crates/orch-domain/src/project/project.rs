//! [`Project`] aggregate root.

use super::display_name::DisplayName;
use super::error::ProjectError;
use super::project_id::ProjectId;
use super::project_path::ProjectPath;

/// Registered workspace project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    id: ProjectId,
    display_name: DisplayName,
    path: ProjectPath,
}

impl Project {
    /// Creates a project when all invariants hold.
    pub fn new(
        id: ProjectId,
        display_name: DisplayName,
        path: ProjectPath,
    ) -> Result<Self, ProjectError> {
        Ok(Self { id, display_name, path })
    }

    /// Project identifier.
    #[must_use]
    pub fn id(&self) -> &ProjectId {
        &self.id
    }

    /// Display label.
    #[must_use]
    pub fn display_name(&self) -> &DisplayName {
        &self.display_name
    }

    /// Workspace root path.
    #[must_use]
    pub fn path(&self) -> &ProjectPath {
        &self.path
    }
}
