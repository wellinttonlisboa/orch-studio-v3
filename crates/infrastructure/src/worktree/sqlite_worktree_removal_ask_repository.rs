//! [`WorktreeRemovalAskRepository`] in the database of this machine.

use application::shared::ports::PortError;
use application::worktree::ports::WorktreeRemovalAskRepository;
use async_trait::async_trait;
use domain::{CardId, ProjectId, WorktreeRemovalAsk, WorktreeRemovalReason};

use crate::shared::database::{Database, Records};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct StoredAsk {
    project_id: String,
    card_id: String,
    human_id: String,
    branch: String,
    path: String,
    dirty: bool,
    reason: String,
    #[serde(default)]
    kept: bool,
}

/// Asks that wait for Keep or Remove.
pub struct SqliteWorktreeRemovalAskRepository {
    items: Records<StoredAsk>,
}

impl SqliteWorktreeRemovalAskRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { items: Records::new(database, "worktree_removal_ask") }
    }

    fn to_domain(row: StoredAsk) -> Result<WorktreeRemovalAsk, PortError> {
        let reason = WorktreeRemovalReason::from_str_token(&row.reason)
            .ok_or_else(|| PortError::Repository(format!("ask reason {}", row.reason)))?;
        Ok(WorktreeRemovalAsk::new(
            row.project_id,
            row.card_id,
            row.human_id,
            row.branch,
            row.path,
            row.dirty,
            reason,
        ))
    }
}

#[async_trait]
impl WorktreeRemovalAskRepository for SqliteWorktreeRemovalAskRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<WorktreeRemovalAsk>, PortError> {
        self.items
            .all(project_id.as_str())
            .await?
            .into_iter()
            .filter(|row| !row.kept)
            .map(Self::to_domain)
            .collect()
    }

    async fn find(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<WorktreeRemovalAsk>, PortError> {
        match self.items.find(project_id.as_str(), card_id.as_str()).await? {
            Some(row) if !row.kept => Ok(Some(Self::to_domain(row)?)),
            Some(_) | None => Ok(None),
        }
    }

    async fn save(&self, ask: &WorktreeRemovalAsk) -> Result<(), PortError> {
        self.items
            .save(
                ask.project_id(),
                ask.card_id(),
                &StoredAsk {
                    project_id: ask.project_id().to_owned(),
                    card_id: ask.card_id().to_owned(),
                    human_id: ask.human_id().to_owned(),
                    branch: ask.branch().to_owned(),
                    path: ask.path().to_owned(),
                    dirty: ask.dirty(),
                    reason: ask.reason().as_str().to_owned(),
                    kept: false,
                },
            )
            .await
    }

    async fn delete(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError> {
        self.items.delete(project_id.as_str(), card_id.as_str()).await.map(drop)
    }

    async fn keep(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError> {
        let Some(mut row) = self.items.find(project_id.as_str(), card_id.as_str()).await? else {
            return Ok(());
        };
        row.kept = true;
        self.items.save(project_id.as_str(), card_id.as_str(), &row).await
    }

    async fn is_settled(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<bool, PortError> {
        Ok(self.items.find(project_id.as_str(), card_id.as_str()).await?.is_some())
    }
}
