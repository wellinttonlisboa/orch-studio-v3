//! [`WorktreeMetadataRepository`] stores per-card worktree records.

use orch_domain::{CardId, CardWorktree, ProjectId};

use crate::shared::ports::PortError;

/// Persists card-linked git worktree metadata per project.
#[async_trait::async_trait]
pub trait WorktreeMetadataRepository: Send + Sync {
    /// Lists stored worktree records for the project.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<CardWorktree>, PortError>;
    /// Finds the record for one card when present.
    async fn find_by_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardWorktree>, PortError>;
    /// Persists or updates worktree metadata.
    async fn save(&self, project_id: &ProjectId, item: &CardWorktree) -> Result<(), PortError>;
    /// Deletes metadata for a card worktree.
    async fn delete(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError>;
}
