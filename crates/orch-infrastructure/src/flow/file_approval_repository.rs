//! File-backed [`ApprovalRepository`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::flow::ports::ApprovalRepository;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{ApprovalId, ApprovalRequest, ApprovalScope, ApprovalStatus, CardId, ProjectId};

use super::flow_file_schema::StoredApproval;
use crate::shared::safe_project_path::{atomic_write, resolve_safe_relative_path};

const ORCH_DIR: &str = ".orch-v3";
const FLOW_DIR: &str = "flow";
const APPROVALS_DIR: &str = "approvals";

pub struct FileApprovalRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileApprovalRepository {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn storage_dir(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join(FLOW_DIR).join(APPROVALS_DIR)
    }

    fn approval_relative_path(id: &ApprovalId) -> String {
        format!("{ORCH_DIR}/{FLOW_DIR}/{APPROVALS_DIR}/{}.json", id.as_str())
    }

    async fn resolve_approval_path(
        &self,
        project_id: &ProjectId,
        id: &ApprovalId,
    ) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        resolve_safe_relative_path(
            Path::new(project.path().as_str()),
            &Self::approval_relative_path(id),
        )
    }

    async fn resolve_storage_dir(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(Self::storage_dir(Path::new(project.path().as_str())))
    }

    fn from_row(row: StoredApproval) -> Result<ApprovalRequest, PortError> {
        let id = ApprovalId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?;
        let card_id = CardId::new(row.card_id).map_err(|e| PortError::Repository(e.to_string()))?;
        let scope = ApprovalScope::new(row.scope_token, row.scope_label)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let status = ApprovalStatus::from_str_token(&row.status)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        Ok(ApprovalRequest::restore(orch_domain::ApprovalRequestRecord {
            id,
            card_id,
            scope,
            status,
            required: row.required,
            requested_by: row.requested_by,
            decided_by: row.decided_by,
            rationale: row.rationale,
            created_at_unix_ms: row.created_at_unix_ms,
            updated_at_unix_ms: row.updated_at_unix_ms,
        }))
    }

    fn to_row(item: &ApprovalRequest) -> StoredApproval {
        StoredApproval {
            id: item.id().as_str().to_owned(),
            card_id: item.card_id().as_str().to_owned(),
            scope_token: item.scope().token().to_owned(),
            scope_label: item.scope().label().to_owned(),
            status: item.status().as_str().to_owned(),
            required: item.required(),
            requested_by: item.requested_by().to_owned(),
            decided_by: item.decided_by().map(str::to_owned),
            rationale: item.rationale().map(str::to_owned),
            created_at_unix_ms: item.created_at_unix_ms(),
            updated_at_unix_ms: item.updated_at_unix_ms(),
        }
    }
}

#[async_trait::async_trait]
impl ApprovalRepository for FileApprovalRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ApprovalRequest>, PortError> {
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
            let row: StoredApproval =
                serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
            out.push(Self::from_row(row)?);
        }
        Ok(out)
    }

    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &ApprovalId,
    ) -> Result<Option<ApprovalRequest>, PortError> {
        let path = self.resolve_approval_path(project_id, id).await?;
        if !path.is_file() {
            return Ok(None);
        }
        let bytes =
            tokio::fs::read(&path).await.map_err(|e| PortError::Repository(e.to_string()))?;
        let row: StoredApproval =
            serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
        Ok(Some(Self::from_row(row)?))
    }

    async fn save(&self, project_id: &ProjectId, item: &ApprovalRequest) -> Result<(), PortError> {
        let path = self.resolve_approval_path(project_id, item.id()).await?;
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
        }
        let row = Self::to_row(item);
        let bytes = serde_json::to_vec_pretty(&row)
            .map_err(|e| PortError::Repository(format!("encode approval: {e}")))?;
        atomic_write(&path, &bytes).await
    }
}
