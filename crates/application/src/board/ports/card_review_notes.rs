//! [`CardReviewNotes`].

use async_trait::async_trait;
use domain::{CardId, CardReviewNote, ProjectId};

use crate::shared::ports::PortError;

/// Inline review notes of a card.
#[async_trait]
pub trait CardReviewNotes: Send + Sync {
    /// The ones of a card, oldest first.
    async fn of(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Vec<CardReviewNote>, PortError>;

    /// Keeps a note.
    async fn add(&self, project_id: &ProjectId, note: &CardReviewNote) -> Result<(), PortError>;

    /// Marks a note resolved. False when it is gone.
    async fn resolve(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        id: &str,
    ) -> Result<bool, PortError>;
}
