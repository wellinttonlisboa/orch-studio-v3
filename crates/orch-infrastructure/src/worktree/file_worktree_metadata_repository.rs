//! File-backed [`WorktreeMetadataRepository`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_application::worktree::ports::WorktreeMetadataRepository;
use orch_domain::{CardId, CardWorktree, ProjectId};

use super::worktree_file_schema::StoredWorktree;
use crate::shared::safe_project_path::atomic_write;

const ORCH_DIR: &str = ".orch-v3";
const FLOW_DIR: &str = "flow";
const WORKTREES_DIR: &str = "worktrees";

pub struct FileWorktreeMetadataRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileWorktreeMetadataRepository {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn storage_dir(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join(FLOW_DIR).join(WORKTREES_DIR)
    }

    async fn resolve_storage_dir(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(Self::storage_dir(Path::new(project.path().as_str())))
    }
}

#[async_trait::async_trait]
impl WorktreeMetadataRepository for FileWorktreeMetadataRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<CardWorktree>, PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(entries) => entries,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(vec![]),
            Err(err) => return Err(PortError::Repository(err.to_string())),
        };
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
            let row: StoredWorktree =
                serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
            let card_id =
                CardId::new(row.card_id).map_err(|e| PortError::Repository(e.to_string()))?;
            out.push(
                CardWorktree::new(card_id, row.branch, row.path, row.head_commit, row.dirty)
                    .map_err(|e| PortError::Repository(e.to_string()))?,
            );
        }
        Ok(out)
    }

    async fn find_by_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardWorktree>, PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        let path = dir.join(format!("{}.json", card_id.as_str()));
        if !path.is_file() {
            return Ok(None);
        }
        let bytes =
            tokio::fs::read(&path).await.map_err(|e| PortError::Repository(e.to_string()))?;
        let row: StoredWorktree =
            serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
        let id = CardId::new(row.card_id).map_err(|e| PortError::Repository(e.to_string()))?;
        Ok(Some(
            CardWorktree::new(id, row.branch, row.path, row.head_commit, row.dirty)
                .map_err(|e| PortError::Repository(e.to_string()))?,
        ))
    }

    async fn save(&self, project_id: &ProjectId, item: &CardWorktree) -> Result<(), PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", dir.display())))?;
        let path = dir.join(format!("{}.json", item.card_id().as_str()));
        let row = StoredWorktree {
            card_id: item.card_id().as_str().to_owned(),
            branch: item.branch().to_owned(),
            path: item.path().to_owned(),
            head_commit: item.head_commit().to_owned(),
            dirty: item.dirty(),
        };
        let bytes = serde_json::to_vec_pretty(&row)
            .map_err(|e| PortError::Repository(format!("encode worktree: {e}")))?;
        atomic_write(&path, &bytes).await
    }

    async fn delete(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        let path = dir.join(format!("{}.json", card_id.as_str()));
        match tokio::fs::remove_file(&path).await {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
            Err(err) => Err(PortError::Repository(err.to_string())),
        }
    }
}
