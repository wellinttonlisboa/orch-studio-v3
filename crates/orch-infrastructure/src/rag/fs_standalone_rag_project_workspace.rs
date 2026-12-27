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
                return Err(PortError::invalid("project.not_a_folder", ""));
            }
            Err(_e) => {
                return Err(PortError::invalid("project.not_a_folder", ""));
            }
        }
        let project_root = parent.join(folder_name);
        if tokio::fs::try_exists(&project_root).await.unwrap_or(false) {
            return Err(PortError::invalid("project.folder_taken", ""));
        }
        tokio::fs::create_dir_all(&project_root)
            .await
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", project_root.display())))?;
        ProjectPath::new(project_root.to_string_lossy().into_owned()).map_err(PortError::rejected)
    }
}
