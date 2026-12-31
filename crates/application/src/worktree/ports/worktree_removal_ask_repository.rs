//! [`WorktreeRemovalAskRepository`].

use async_trait::async_trait;
use domain::{CardId, ProjectId, WorktreeRemovalAsk};

use crate::shared::ports::PortError;

/// Pending asks to remove a card worktree.
#[async_trait]
pub trait WorktreeRemovalAskRepository: Send + Sync {
    /// Asks of a project.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<WorktreeRemovalAsk>, PortError>;

    /// Ask of one card, when it waits.
    async fn find(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<WorktreeRemovalAsk>, PortError>;

    /// Stores or replaces the ask of a card.
    async fn save(&self, ask: &WorktreeRemovalAsk) -> Result<(), PortError>;

    /// Forgets the ask of a card.
    async fn delete(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError>;

    /// Remembers Keep so the same merge or Done does not ask again.
    async fn keep(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError>;

    /// Whether this card already waits, or Keep was chosen.
    async fn is_settled(&self, project_id: &ProjectId, card_id: &CardId)
    -> Result<bool, PortError>;
}
