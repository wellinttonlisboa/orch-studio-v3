//! [`SqliteWorktreeMetadataRepository`].

use orch_application::shared::ports::PortError;
use orch_application::worktree::ports::WorktreeMetadataRepository;
use orch_domain::{CardId, CardWorktree, ProjectId};

use super::stored_worktree::StoredWorktree;
use crate::shared::database::{Database, Records};

/// Worktrees of the cards of each project, on this machine.
pub struct SqliteWorktreeMetadataRepository {
    items: Records<StoredWorktree>,
}

impl SqliteWorktreeMetadataRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { items: Records::new(database, "worktree") }
    }

    fn to_stored(item: &CardWorktree) -> StoredWorktree {
        StoredWorktree {
            card_id: item.card_id().as_str().to_owned(),
            branch: item.branch().to_owned(),
            path: item.path().to_owned(),
            head_commit: item.head_commit().to_owned(),
            dirty: item.dirty(),
        }
    }

    fn from_stored(row: StoredWorktree) -> Result<CardWorktree, PortError> {
        let card_id = CardId::new(row.card_id).map_err(|e| PortError::Repository(e.to_string()))?;
        CardWorktree::new(card_id, row.branch, row.path, row.head_commit, row.dirty)
            .map_err(|e| PortError::Repository(e.to_string()))
    }
}

#[async_trait::async_trait]
impl WorktreeMetadataRepository for SqliteWorktreeMetadataRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<CardWorktree>, PortError> {
        self.items.all(project_id.as_str()).await?.into_iter().map(Self::from_stored).collect()
    }

    async fn find_by_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardWorktree>, PortError> {
        let found = self.items.find(project_id.as_str(), card_id.as_str()).await?;
        found.map(Self::from_stored).transpose()
    }

    async fn save(&self, project_id: &ProjectId, item: &CardWorktree) -> Result<(), PortError> {
        let row = Self::to_stored(item);
        self.items.save(project_id.as_str(), item.card_id().as_str(), &row).await
    }

    async fn delete(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError> {
        self.items.delete(project_id.as_str(), card_id.as_str()).await.map(drop)
    }
}
