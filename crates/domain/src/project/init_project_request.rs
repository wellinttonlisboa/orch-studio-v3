//! [`InitProjectRequest`] command payload for project bootstrap.

use super::display_name::DisplayName;
use super::project_path::ProjectPath;

/// Parameters for initializing a new Code Studio workspace on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitProjectRequest {
    path: ProjectPath,
    display_name: Option<DisplayName>,
    init_git: bool,
    project_id: String,
}

impl InitProjectRequest {
    /// Command payload.
    #[must_use]
    pub fn new(
        path: ProjectPath,
        display_name: Option<DisplayName>,
        init_git: bool,
        project_id: impl Into<String>,
    ) -> Self {
        Self { path, display_name, init_git, project_id: project_id.into() }
    }

    /// Workspace root path.
    #[must_use]
    pub fn path(&self) -> &ProjectPath {
        &self.path
    }

    /// Optional display name override.
    #[must_use]
    pub fn display_name(&self) -> Option<&DisplayName> {
        self.display_name.as_ref()
    }

    /// Whether to run `git init` when not already a repo.
    #[must_use]
    pub const fn init_git(&self) -> bool {
        self.init_git
    }

    /// Slug written into `project.json`.
    #[must_use]
    pub fn project_id(&self) -> &str {
        &self.project_id
    }
}
