//! [`RemoveCardFollowUpHandler`].

use domain::{CardId, ProjectId};

use crate::board::ports::CardFollowUps;
use crate::shared::ports::PortError;

/// A follow-up that does not go anymore.
pub struct RemoveCardFollowUpQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Which one.
    pub follow_up_id: String,
}

/// Takes a follow-up out of the queue of a card.
pub struct RemoveCardFollowUpHandler<'a> {
    follow_ups: &'a dyn CardFollowUps,
}

impl<'a> RemoveCardFollowUpHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(follow_ups: &'a dyn CardFollowUps) -> Self {
        Self { follow_ups }
    }

    /// Fails when the follow-up already went.
    pub async fn handle(&self, query: RemoveCardFollowUpQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let found = self.follow_ups.remove(&project_id, &card_id, &query.follow_up_id).await?;
        if found {
            Ok(())
        } else {
            Err(PortError::missing("card.follow_up_gone", query.follow_up_id))
        }
    }
}
