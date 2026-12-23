//! Filesystem [`StandaloneRagProjectWorkspace`] adapter.

use std::path::PathBuf;

use orch_application::rag::ports::StandaloneRagProjectWorkspace;
use orch_application::shared::ports::PortError;
use orch_domain::ProjectPath;

/// Tokio-backed directory preparation for standalone RAG projects.
#[derive(Debug, Default, Clone, Copy)]
pub struct FsStandaloneRagProjectWorkspace;

#[async_trait::async_trait]
impl StandaloneRagProjectWorkspace for FsStandaloneRagProjectWorkspace {
    async fn prepare_directory(
        &self,
        parent_path: &str,
        folder_name: &str,
    ) -> Result<ProjectPath, PortError> {
        let parent = PathBuf::from(parent_path);
        let meta = tokio::fs::metadata(&parent).await;
        match meta {
            Ok(m) if m.is_dir() => {}
            Ok(_) => {
                return Err(PortError::Validation("parent_path is not a directory".into()));
            }
            Err(e) => {
                return Err(PortError::Validation(format!("parent_path is not a directory: {e}")));
            }
        }
        let project_root = parent.join(folder_name);
        if tokio::fs::try_exists(&project_root).await.unwrap_or(false) {
            return Err(PortError::Validation("target directory already exists".into()));
        }
        tokio::fs::create_dir_all(&project_root)
            .await
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", project_root.display())))?;
        ProjectPath::new(project_root.to_string_lossy().into_owned())
            .map_err(|e| PortError::Validation(e.to_string()))
    }
}
