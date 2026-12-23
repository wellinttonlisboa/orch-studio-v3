//! [`WorktreeMetadataRepository`] stores per-card worktree records.

use orch_domain::{CardId, CardWorktree, ProjectId};

use crate::shared::ports::PortError;

#[async_trait::async_trait]
pub trait WorktreeMetadataRepository: Send + Sync {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<CardWorktree>, PortError>;
    async fn find_by_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardWorktree>, PortError>;
    async fn save(&self, project_id: &ProjectId, item: &CardWorktree) -> Result<(), PortError>;
    async fn delete(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError>;
}
