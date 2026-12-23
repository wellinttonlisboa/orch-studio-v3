//! Outbound port for standalone RAG project directory preparation.

use orch_domain::ProjectPath;

use crate::shared::ports::PortError;

/// Prepares a new project directory under a parent path (no registration).
#[async_trait::async_trait]
pub trait StandaloneRagProjectWorkspace: Send + Sync {
    /// Ensures `parent_path` is a directory, creates `parent_path/folder_name` if absent.
    async fn prepare_directory(
        &self,
        parent_path: &str,
        folder_name: &str,
    ) -> Result<ProjectPath, PortError>;
}
