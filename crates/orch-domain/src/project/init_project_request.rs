//! [`InitProjectRequest`] command payload for project bootstrap.

/// Parameters for initializing a new Orch workspace on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitProjectRequest {
    path: String,
    display_name: Option<String>,
    init_git: bool,
    project_id: String,
}

impl InitProjectRequest {
    /// Command payload.
    #[must_use]
    pub fn new(
        path: impl Into<String>,
        display_name: Option<String>,
        init_git: bool,
        project_id: impl Into<String>,
    ) -> Self {
        Self { path: path.into(), display_name, init_git, project_id: project_id.into() }
    }

    /// Workspace root path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Optional display name override.
    #[must_use]
    pub fn display_name(&self) -> Option<&str> {
        self.display_name.as_deref()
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
