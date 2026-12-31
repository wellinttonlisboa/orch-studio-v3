//! [`ResolveCardReviewNoteHandler`].

use domain::{CardId, ProjectId};

use crate::board::ports::CardReviewNotes;
use crate::shared::ports::PortError;

/// Which note a person marked resolved.
pub struct ResolveCardReviewNoteQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Note id.
    pub note_id: String,
}

/// Marks an inline review note resolved.
pub struct ResolveCardReviewNoteHandler<'a> {
    notes: &'a dyn CardReviewNotes,
}

impl<'a> ResolveCardReviewNoteHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(notes: &'a dyn CardReviewNotes) -> Self {
        Self { notes }
    }

    /// Resolves the note, or says that it is gone.
    pub async fn handle(&self, query: ResolveCardReviewNoteQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        if self.notes.resolve(&project_id, &card_id, &query.note_id).await? {
            Ok(())
        } else {
            Err(PortError::missing("note.not_found", query.note_id))
        }
    }
}
