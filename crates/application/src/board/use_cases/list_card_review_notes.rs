//! [`ListCardReviewNotesHandler`].

use domain::{CardId, CardReviewNote, ProjectId};

use crate::board::ports::CardReviewNotes;
use crate::shared::ports::PortError;

/// Query of the inline review notes of a card.
pub struct ListCardReviewNotesQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}

/// Lists the inline review notes of a card.
pub struct ListCardReviewNotesHandler<'a> {
    notes: &'a dyn CardReviewNotes,
}

impl<'a> ListCardReviewNotesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(notes: &'a dyn CardReviewNotes) -> Self {
        Self { notes }
    }

    /// The ones of the card, oldest first.
    pub async fn handle(
        &self,
        query: ListCardReviewNotesQuery,
    ) -> Result<Vec<CardReviewNote>, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        self.notes.of(&project_id, &card_id).await
    }
}
