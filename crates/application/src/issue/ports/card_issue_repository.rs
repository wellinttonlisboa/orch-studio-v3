//! [`CardIssueRepository`].

use domain::{CardId, CardIssue, ProjectId};

use crate::shared::ports::PortError;

/// Keeps the issue of each card: which one it is goes to the team, its words stay on this computer.
#[async_trait::async_trait]
pub trait CardIssueRepository: Send + Sync {
    /// Issues of the cards of a project.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<(CardId, CardIssue)>, PortError>;

    /// Issue of a card.
    async fn find(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardIssue>, PortError>;

    /// Adds or replaces the issue of a card.
    async fn save(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        issue: &CardIssue,
    ) -> Result<(), PortError>;

    /// Forgets the issue of a card, if it has one.
    async fn forget(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError>;
}
