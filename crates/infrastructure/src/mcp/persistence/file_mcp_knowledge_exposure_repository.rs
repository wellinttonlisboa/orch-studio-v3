//! File-backed [`McpKnowledgeExposureRepository`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use application::mcp::ports::McpKnowledgeExposureRepository;
use application::project::ports::ProjectRepository;
use application::shared::ports::PortError;
use domain::{McpKnowledgeExposure, PROJECT_DIR, ProjectId};

use super::mcp_stored_schema::StoredMcpKnowledgeExposure;

const EXPOSURE_FILE: &str = "mcp/rag_exposure.json";

/// Persists `.code/mcp/rag_exposure.json` per project.
pub struct FileMcpKnowledgeExposureRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileMcpKnowledgeExposureRepository {
    /// Creates the adapter.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn exposure_path(project_root: &Path) -> PathBuf {
        project_root.join(PROJECT_DIR).join(EXPOSURE_FILE)
    }

    async fn project_root(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        Ok(PathBuf::from(project.path().as_str()))
    }
}

#[async_trait::async_trait]
impl McpKnowledgeExposureRepository for FileMcpKnowledgeExposureRepository {
    async fn get(&self, project_id: &ProjectId) -> Result<McpKnowledgeExposure, PortError> {
        let root = self.project_root(project_id).await?;
        let path = Self::exposure_path(&root);
        if !path.exists() {
            return Ok(McpKnowledgeExposure::default_enabled());
        }
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        let row: StoredMcpKnowledgeExposure = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
        Ok(McpKnowledgeExposure { search: row.search, list: row.list })
    }

    async fn set(
        &self,
        project_id: &ProjectId,
        exposure: &McpKnowledgeExposure,
    ) -> Result<(), PortError> {
        let root = self.project_root(project_id).await?;
        let path = Self::exposure_path(&root);
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
        }
        let row = StoredMcpKnowledgeExposure { search: exposure.search, list: exposure.list };
        let bytes = serde_json::to_vec_pretty(&row)
            .map_err(|e| PortError::Repository(format!("encode exposure: {e}")))?;
        tokio::fs::write(&path, bytes)
            .await
            .map_err(|e| PortError::Repository(format!("write {}: {e}", path.display())))
    }
}
