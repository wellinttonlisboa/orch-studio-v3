//! [`CardFollowUps`].

use async_trait::async_trait;
use domain::{CardFollowUp, CardId, ProjectId};

use crate::shared::ports::PortError;

/// Messages that wait for the agent of a card. Each change stands alone.
#[async_trait]
pub trait CardFollowUps: Send + Sync {
    /// The ones of a card, the next first.
    async fn of(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Vec<CardFollowUp>, PortError>;

    /// Puts a follow-up at the end.
    async fn add(&self, project_id: &ProjectId, follow_up: &CardFollowUp) -> Result<(), PortError>;

    /// Changes the text of a follow-up. False when it already went.
    async fn rewrite(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        id: &str,
        content: &str,
    ) -> Result<bool, PortError>;

    /// Takes a follow-up out. False when it already went.
    async fn remove(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        id: &str,
    ) -> Result<bool, PortError>;

    /// Takes the first follow-up of a card, when there is one.
    async fn take_next(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardFollowUp>, PortError>;
}
