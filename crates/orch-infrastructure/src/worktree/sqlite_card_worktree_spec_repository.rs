//! [`SqliteCardWorktreeSpecRepository`].

use orch_application::shared::ports::PortError;
use orch_application::worktree::ports::CardWorktreeSpecRepository;
use orch_domain::{
    CardId, CardWorktreeSpec, GitBranchName, ProjectId, RestoreCardWorktreeSpecInput,
};

use super::stored_card_worktree_spec::StoredCardWorktreeSpec;
use crate::shared::database::{Database, Records};

/// Branch and folder planned for the worktree of each card.
pub struct SqliteCardWorktreeSpecRepository {
    items: Records<StoredCardWorktreeSpec>,
}

impl SqliteCardWorktreeSpecRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { items: Records::new(database, "worktree_spec") }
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
impl CardWorktreeSpecRepository for SqliteCardWorktreeSpecRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<CardWorktreeSpec>, PortError> {
        self.items.all(project_id.as_str()).await?.into_iter().map(Self::from_stored).collect()
    }

    async fn find_by_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardWorktreeSpec>, PortError> {
        let found = self.items.find(project_id.as_str(), card_id.as_str()).await?;
        found.map(Self::from_stored).transpose()
    }

    async fn save(&self, project_id: &ProjectId, item: &CardWorktreeSpec) -> Result<(), PortError> {
        let row = Self::to_stored(item);
        self.items.save(project_id.as_str(), item.card_id().as_str(), &row).await
    }

    async fn delete(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError> {
        self.items.delete(project_id.as_str(), card_id.as_str()).await.map(drop)
    }
}
