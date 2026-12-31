//! [`ListCardFollowUpsHandler`].

use domain::{CardFollowUp, CardId, ProjectId};

use crate::board::ports::CardFollowUps;
use crate::shared::ports::PortError;

/// Query of the follow-ups of a card.
pub struct ListCardFollowUpsQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}

/// Lists the follow-ups that wait for the agent of a card.
pub struct ListCardFollowUpsHandler<'a> {
    follow_ups: &'a dyn CardFollowUps,
}

impl<'a> ListCardFollowUpsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(follow_ups: &'a dyn CardFollowUps) -> Self {
        Self { follow_ups }
    }

    /// The ones of the card, the next first.
    pub async fn handle(
        &self,
        query: ListCardFollowUpsQuery,
    ) -> Result<Vec<CardFollowUp>, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        self.follow_ups.of(&project_id, &card_id).await
    }
}
