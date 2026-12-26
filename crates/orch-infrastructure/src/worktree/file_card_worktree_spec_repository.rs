//! File-backed [`CardWorktreeSpecRepository`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_application::worktree::ports::CardWorktreeSpecRepository;
use orch_domain::{
    CardId, CardWorktreeSpec, GitBranchName, ProjectId, RestoreCardWorktreeSpecInput,
};

use super::card_worktree_spec_schema::StoredCardWorktreeSpec;
use crate::shared::safe_project_path::atomic_write;

const ORCH_DIR: &str = ".orch-v3";
const FLOW_DIR: &str = "flow";
const SPECS_DIR: &str = "worktree_specs";

pub struct FileCardWorktreeSpecRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileCardWorktreeSpecRepository {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn storage_dir(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join(FLOW_DIR).join(SPECS_DIR)
    }

    async fn resolve_storage_dir(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(Self::storage_dir(Path::new(project.path().as_str())))
    }

    fn to_stored(spec: &CardWorktreeSpec) -> StoredCardWorktreeSpec {
        StoredCardWorktreeSpec {
            card_id: spec.card_id().as_str().to_owned(),
            base_remote: spec.base_remote().to_owned(),
            base_branch: spec.base_branch().as_str().to_owned(),
            base_sha: spec.base_sha().to_owned(),
            branch_name: spec.branch_name().as_str().to_owned(),
            worktree_path: spec.worktree_path().to_owned(),
            materialized: spec.materialized(),
            base_from_policy: spec.base_from_policy(),
            override_reason: spec.override_reason().map(str::to_owned),
        }
    }

    fn from_stored(row: StoredCardWorktreeSpec) -> Result<CardWorktreeSpec, PortError> {
        let card_id = CardId::new(row.card_id).map_err(|e| PortError::Repository(e.to_string()))?;
        let base_branch = GitBranchName::new(row.base_branch)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let branch_name = GitBranchName::new(row.branch_name)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        RestoreCardWorktreeSpecInput {
            card_id,
            base_remote: row.base_remote,
            base_branch,
            base_sha: row.base_sha,
            branch_name,
            worktree_path: row.worktree_path,
            materialized: row.materialized,
            base_from_policy: row.base_from_policy,
            override_reason: row.override_reason,
        }
        .into_spec()
        .map_err(|e| PortError::Repository(e.to_string()))
    }
}

#[async_trait::async_trait]
impl CardWorktreeSpecRepository for FileCardWorktreeSpecRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<CardWorktreeSpec>, PortError> {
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
            if entry.path().extension().is_none_or(|e| e != "json") {
                continue;
            }
            let bytes = tokio::fs::read(entry.path())
                .await
                .map_err(|e| PortError::Repository(e.to_string()))?;
            let row: StoredCardWorktreeSpec =
                serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
            out.push(Self::from_stored(row)?);
        }
        Ok(out)
    }

    async fn find_by_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardWorktreeSpec>, PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        let path = dir.join(format!("{}.json", card_id.as_str()));
        let bytes = match tokio::fs::read(&path).await {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(PortError::Repository(err.to_string())),
        };
        let row: StoredCardWorktreeSpec =
            serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
        Ok(Some(Self::from_stored(row)?))
    }

    async fn save(&self, project_id: &ProjectId, spec: &CardWorktreeSpec) -> Result<(), PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| PortError::Io(format!("mkdir {}: {e}", dir.display())))?;
        let path = dir.join(format!("{}.json", spec.card_id().as_str()));
        let stored = Self::to_stored(spec);
        let bytes = serde_json::to_vec_pretty(&stored)
            .map_err(|e| PortError::Repository(format!("encode spec: {e}")))?;
        atomic_write(&path, &bytes).await
    }

    async fn delete(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        let path = dir.join(format!("{}.json", card_id.as_str()));
        match tokio::fs::remove_file(&path).await {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
            Err(err) => Err(PortError::Io(err.to_string())),
        }
    }
}
