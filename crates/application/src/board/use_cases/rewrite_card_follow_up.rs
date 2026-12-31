//! [`RewriteCardFollowUpHandler`].

use domain::{CardFollowUp, CardId, ProjectId};

use crate::board::ports::CardFollowUps;
use crate::shared::ports::PortError;

/// New words for a follow-up that still waits.
pub struct RewriteCardFollowUpQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Which one.
    pub follow_up_id: String,
    /// The new text.
    pub content: String,
}

/// Changes the text of a follow-up that still waits.
pub struct RewriteCardFollowUpHandler<'a> {
    follow_ups: &'a dyn CardFollowUps,
}

impl<'a> RewriteCardFollowUpHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(follow_ups: &'a dyn CardFollowUps) -> Self {
        Self { follow_ups }
    }

    /// Fails when the follow-up already went.
    pub async fn handle(&self, query: RewriteCardFollowUpQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let content = CardFollowUp::content_of(&query.content).map_err(PortError::rejected)?;
        let found =
            self.follow_ups.rewrite(&project_id, &card_id, &query.follow_up_id, &content).await?;
        if found {
            Ok(())
        } else {
            Err(PortError::missing("card.follow_up_gone", query.follow_up_id))
        }
    }
}
