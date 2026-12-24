//! [`ProjectFileLister`] lists one directory level.

use async_trait::async_trait;
use orch_domain::ProjectFileEntry;

use crate::shared::ports::PortError;

/// Lists files under a resolved directory inside a project.
#[async_trait]
pub trait ProjectFileLister: Send + Sync {
    /// Lists immediate children of `root_relative` (empty string = project root).
    async fn list_directory(
        &self,
        project_path: &orch_domain::ProjectPath,
        root_relative: &str,
        search: Option<&str>,
    ) -> Result<Vec<ProjectFileEntry>, PortError>;
}
