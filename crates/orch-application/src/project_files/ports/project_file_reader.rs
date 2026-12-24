//! [`ProjectFileReader`] reads a text file preview.

use async_trait::async_trait;
use orch_domain::{ProjectFilePreview, ProjectPath};

use crate::shared::ports::PortError;

/// Reads a bounded UTF-8 preview for a project-relative file.
#[async_trait]
pub trait ProjectFileReader: Send + Sync {
    /// Reads `relative_path` under `project_path`.
    async fn read_preview(
        &self,
        project_path: &ProjectPath,
        relative_path: &str,
    ) -> Result<ProjectFilePreview, PortError>;
}
