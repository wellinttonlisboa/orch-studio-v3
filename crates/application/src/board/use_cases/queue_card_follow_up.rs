//! [`QueueCardFollowUpHandler`].

use domain::{CardFollowUp, CardId, ProjectId};

use crate::board::ports::CardFollowUps;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use crate::shared::unique_entity_id::unique_entity_id;

/// What a person wrote for the agent of a card.
pub struct QueueCardFollowUpQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// What it says.
    pub content: String,
    /// CLI that answers it.
    pub provider_slug: String,
    /// Model, when the person picked one.
    pub model_id: Option<String>,
    /// Effort, when the person picked one.
    pub reasoning_effort: Option<String>,
}

/// Puts a follow-up at the end of the queue of a card.
pub struct QueueCardFollowUpHandler<'a> {
    follow_ups: &'a dyn CardFollowUps,
    clock: &'a dyn Clock,
}

impl<'a> QueueCardFollowUpHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(follow_ups: &'a dyn CardFollowUps, clock: &'a dyn Clock) -> Self {
        Self { follow_ups, clock }
    }

    /// The follow-up that was kept.
    pub async fn handle(&self, query: QueueCardFollowUpQuery) -> Result<CardFollowUp, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let now = domain_unix_ms(self.clock)?;
        let follow_up = CardFollowUp::new(
            unique_entity_id("follow", now),
            card_id,
            &query.content,
            query.provider_slug,
            query.model_id,
            query.reasoning_effort,
        )
        .map_err(PortError::rejected)?;
        self.follow_ups.add(&project_id, &follow_up).await?;
        Ok(follow_up)
    }
}
