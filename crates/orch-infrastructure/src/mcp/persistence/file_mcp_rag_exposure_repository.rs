//! File-backed [`McpRagExposureRepository`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::mcp::ports::McpRagExposureRepository;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{McpRagExposure, ProjectId};

use super::mcp_stored_schema::StoredMcpRagExposure;

const ORCH_DIR: &str = ".orch-v3";
const EXPOSURE_FILE: &str = "mcp/rag_exposure.json";

/// Persists `.orch-v3/mcp/rag_exposure.json` per project.
pub struct FileMcpRagExposureRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileMcpRagExposureRepository {
    /// Creates the adapter.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn exposure_path(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join(EXPOSURE_FILE)
    }

    async fn project_root(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(PathBuf::from(project.path().as_str()))
    }
}

#[async_trait::async_trait]
impl McpRagExposureRepository for FileMcpRagExposureRepository {
    async fn get(&self, project_id: &ProjectId) -> Result<McpRagExposure, PortError> {
        let root = self.project_root(project_id).await?;
        let path = Self::exposure_path(&root);
        if !path.exists() {
            return Ok(McpRagExposure::default_enabled());
        }
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        let row: StoredMcpRagExposure = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
        Ok(McpRagExposure::new(
            row.expose_rag_search,
            row.expose_rag_status,
            row.expose_knowledge_list,
        ))
    }

    async fn set(
        &self,
        project_id: &ProjectId,
        exposure: &McpRagExposure,
    ) -> Result<(), PortError> {
        let root = self.project_root(project_id).await?;
        let path = Self::exposure_path(&root);
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
        }
        let row = StoredMcpRagExposure {
            expose_rag_search: exposure.expose_rag_search(),
            expose_rag_status: exposure.expose_rag_status(),
            expose_knowledge_list: exposure.expose_knowledge_list(),
        };
        let bytes = serde_json::to_vec_pretty(&row)
            .map_err(|e| PortError::Repository(format!("encode exposure: {e}")))?;
        tokio::fs::write(&path, bytes)
            .await
            .map_err(|e| PortError::Repository(format!("write {}: {e}", path.display())))
    }
}
