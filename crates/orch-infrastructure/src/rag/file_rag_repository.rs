//! File-backed [`RagRepository`].

use std::path::Path;
use std::sync::Arc;

use orch_application::project::ports::ProjectRepository;
use orch_application::rag::ports::RagRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{ProjectId, RagConfig, RagIndexStatus};

use super::local_rag_index::read_index_meta;
use super::rag_paths::config_path;
use super::rag_stored_schema::StoredRagConfig;

/// Reads/writes `config.json` and derives status from the SQLite index.
pub struct FileRagRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileRagRepository {
    /// Creates the adapter.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    async fn project_root(&self, project_id: &ProjectId) -> Result<std::path::PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(Path::new(project.path().as_str()).to_path_buf())
    }

    fn domain_from_stored(row: StoredRagConfig) -> Result<RagConfig, PortError> {
        RagConfig::new(
            row.enabled,
            row.chunk_size,
            row.chunk_overlap,
            row.include_globs,
            row.exclude_globs,
        )
        .map_err(|e| PortError::Repository(e.to_string()))
    }

    fn stored_from_domain(config: &RagConfig) -> StoredRagConfig {
        StoredRagConfig {
            enabled: config.enabled(),
            chunk_size: config.chunk_size(),
            chunk_overlap: config.chunk_overlap(),
            include_globs: config.include_globs().to_vec(),
            exclude_globs: config.exclude_globs().to_vec(),
        }
    }
}

#[async_trait::async_trait]
impl RagRepository for FileRagRepository {
    async fn get_config(&self, project_id: &ProjectId) -> Result<RagConfig, PortError> {
        let root = self.project_root(project_id).await?;
        let path = config_path(&root);
        if !path.exists() {
            return Ok(RagConfig::default_disabled());
        }
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        let row: StoredRagConfig = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
        Self::domain_from_stored(row)
    }

    async fn save_config(
        &self,
        project_id: &ProjectId,
        config: &RagConfig,
    ) -> Result<(), PortError> {
        let root = self.project_root(project_id).await?;
        let dir = super::rag_paths::rag_dir(&root);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", dir.display())))?;
        let path = config_path(&root);
        let row = Self::stored_from_domain(config);
        let bytes = serde_json::to_vec_pretty(&row)
            .map_err(|e| PortError::Repository(format!("encode rag config: {e}")))?;
        tokio::fs::write(&path, bytes)
            .await
            .map_err(|e| PortError::Repository(format!("write {}: {e}", path.display())))
    }

    async fn get_status(&self, project_id: &ProjectId) -> Result<RagIndexStatus, PortError> {
        let root = self.project_root(project_id).await?;
        let config = self.get_config(project_id).await?;
        let meta = read_index_meta(&root)?;
        let indexed = super::rag_paths::index_db_path(&root).exists() && meta.chunk_count > 0;
        Ok(RagIndexStatus::new(
            config.enabled(),
            indexed,
            meta.document_count,
            meta.chunk_count,
            meta.last_indexed_at_unix_ms,
            meta.last_error,
        ))
    }
}
