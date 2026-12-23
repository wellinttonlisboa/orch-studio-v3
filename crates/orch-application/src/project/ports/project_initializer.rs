//! [`ProjectInitializer`] workspace bootstrap port.

use async_trait::async_trait;
use orch_domain::{InitProjectRequest, ProjectInitResult};

use crate::shared::ports::PortError;

/// Creates Orch v3 workspace files on disk.
#[async_trait]
pub trait ProjectInitializer: Send + Sync {
    /// Writes starter files; does not register the project.
    async fn initialize(
        &self,
        request: &InitProjectRequest,
    ) -> Result<ProjectInitBootstrap, PortError>;
}

/// Files touched before project registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInitBootstrap {
    /// Paths created.
    pub created_files: Vec<String>,
    /// Paths skipped because they already existed.
    pub skipped_files: Vec<String>,
    /// Whether `git init` ran.
    pub git_initialized: bool,
}

impl ProjectInitBootstrap {
    /// Merges bootstrap output into a full result once the project is registered.
    #[must_use]
    pub fn into_result(self, project: orch_domain::Project) -> ProjectInitResult {
        ProjectInitResult::new(
            project,
            self.created_files,
            self.skipped_files,
            self.git_initialized,
        )
    }
}
