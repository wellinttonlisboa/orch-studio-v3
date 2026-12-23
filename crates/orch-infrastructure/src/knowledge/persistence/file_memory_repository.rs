//! File-backed [`MemoryRepository`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::knowledge::ports::MemoryRepository;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{MemoryId, ProjectId, ProjectMemory};

use super::knowledge_file_schema::StoredMemory;

const ORCH_DIR: &str = ".orch-v3";

pub struct FileMemoryRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileMemoryRepository {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn storage_dir(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join("knowledge").join("memories")
    }

    async fn dir_for(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        let dir = Self::storage_dir(Path::new(project.path().as_str()));
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", dir.display())))?;
        Ok(dir)
    }

    fn from_row(row: StoredMemory) -> Result<ProjectMemory, PortError> {
        let id = MemoryId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?;
        ProjectMemory::restore(
            id,
            row.title,
            row.content,
            row.tags,
            row.source,
            row.kind,
            row.created_at_unix_ms,
            row.updated_at_unix_ms,
        )
        .map_err(|e| PortError::Repository(e.to_string()))
    }
}

#[async_trait::async_trait]
impl MemoryRepository for FileMemoryRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ProjectMemory>, PortError> {
        let dir = self.dir_for(project_id).await?;
        let mut entries =
            tokio::fs::read_dir(&dir).await.map_err(|e| PortError::Repository(e.to_string()))?;
        let mut out = Vec::new();
        while let Some(entry) =
            entries.next_entry().await.map_err(|e| PortError::Repository(e.to_string()))?
        {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            let bytes =
                tokio::fs::read(&path).await.map_err(|e| PortError::Repository(e.to_string()))?;
            let row: StoredMemory =
                serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
            out.push(Self::from_row(row)?);
        }
        Ok(out)
    }

    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &MemoryId,
    ) -> Result<Option<ProjectMemory>, PortError> {
        let dir = self.dir_for(project_id).await?;
        let path = dir.join(format!("{}.json", id.as_str()));
        if !path.exists() {
            return Ok(None);
        }
        let bytes =
            tokio::fs::read(&path).await.map_err(|e| PortError::Repository(e.to_string()))?;
        let row: StoredMemory =
            serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
        Ok(Some(Self::from_row(row)?))
    }

    async fn save(&self, project_id: &ProjectId, item: &ProjectMemory) -> Result<(), PortError> {
        let dir = self.dir_for(project_id).await?;
        let path = dir.join(format!("{}.json", item.id().as_str()));
        let row = StoredMemory {
            id: item.id().as_str().to_owned(),
            title: item.title().to_owned(),
            content: item.content().to_owned(),
            tags: item.tags().to_vec(),
            source: item.source().to_owned(),
            kind: item.kind().to_owned(),
            created_at_unix_ms: item.created_at_unix_ms(),
            updated_at_unix_ms: item.updated_at_unix_ms(),
        };
        let bytes =
            serde_json::to_vec_pretty(&row).map_err(|e| PortError::Repository(e.to_string()))?;
        tokio::fs::write(&path, bytes).await.map_err(|e| PortError::Repository(e.to_string()))
    }

    async fn delete(&self, project_id: &ProjectId, id: &MemoryId) -> Result<(), PortError> {
        let dir = self.dir_for(project_id).await?;
        let path = dir.join(format!("{}.json", id.as_str()));
        if path.exists() {
            tokio::fs::remove_file(&path)
                .await
                .map_err(|e| PortError::Repository(e.to_string()))?;
        }
        Ok(())
    }
}
