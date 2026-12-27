//! [`ProjectInitResult`] outcome of workspace bootstrap.

use super::Project;

/// Files created and project registered after init.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInitResult {
    project: Project,
    created_files: Vec<String>,
    skipped_files: Vec<String>,
    git_initialized: bool,
}

impl ProjectInitResult {
    /// Bootstrap outcome.
    #[must_use]
    pub fn new(
        project: Project,
        created_files: Vec<String>,
        skipped_files: Vec<String>,
        git_initialized: bool,
    ) -> Self {
        Self { project, created_files, skipped_files, git_initialized }
    }

    /// Registered project aggregate.
    #[must_use]
    pub fn project(&self) -> &Project {
        &self.project
    }

    /// Paths that were written.
    #[must_use]
    pub fn created_files(&self) -> &[String] {
        &self.created_files
    }

    /// Paths that already existed.
    #[must_use]
    pub fn skipped_files(&self) -> &[String] {
        &self.skipped_files
    }

    /// Whether `git init` ran during bootstrap.
    #[must_use]
    pub const fn git_initialized(&self) -> bool {
        self.git_initialized
    }
}
