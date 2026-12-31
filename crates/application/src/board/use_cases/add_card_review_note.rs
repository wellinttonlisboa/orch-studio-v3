//! [`AddCardReviewNoteHandler`].

use domain::{CardFollowUp, CardId, CardReviewNote, ProjectId};

use crate::board::ports::{CardFollowUps, CardReviewNotes};
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use crate::shared::unique_entity_id::unique_entity_id;

/// An inline note a person wrote on a worktree line.
pub struct AddCardReviewNoteQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// File in the worktree.
    pub path: String,
    /// Line the note is anchored to.
    pub line: u32,
    /// What it says.
    pub content: String,
    /// CLI that answers the follow-up.
    pub provider_slug: String,
    /// Model, when the person picked one.
    pub model_id: Option<String>,
    /// Effort, when the person picked one.
    pub reasoning_effort: Option<String>,
}

/// The note that was kept, and the follow-up queued for the agent.
pub struct AddCardReviewNoteOutput {
    /// The note.
    pub note: CardReviewNote,
    /// The follow-up that carries the file and line into the Chat IDE queue.
    pub follow_up: CardFollowUp,
}

/// Keeps an inline review note and queues it for the agent of the card.
pub struct AddCardReviewNoteHandler<'a> {
    notes: &'a dyn CardReviewNotes,
    follow_ups: &'a dyn CardFollowUps,
    clock: &'a dyn Clock,
}

impl<'a> AddCardReviewNoteHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        notes: &'a dyn CardReviewNotes,
        follow_ups: &'a dyn CardFollowUps,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { notes, follow_ups, clock }
    }

    /// The note and the follow-up that were kept.
    pub async fn handle(
        &self,
        query: AddCardReviewNoteQuery,
    ) -> Result<AddCardReviewNoteOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let now = domain_unix_ms(self.clock)?;
        let note = CardReviewNote::new(
            unique_entity_id("note", now),
            card_id.clone(),
            &query.path,
            query.line,
            &query.content,
            false,
        )
        .map_err(PortError::rejected)?;
        let follow_up = CardFollowUp::new(
            unique_entity_id("follow", now),
            card_id,
            &note.follow_up_text(),
            query.provider_slug,
            query.model_id,
            query.reasoning_effort,
        )
        .map_err(PortError::rejected)?;
        self.notes.add(&project_id, &note).await?;
        self.follow_ups.add(&project_id, &follow_up).await?;
        Ok(AddCardReviewNoteOutput { note, follow_up })
    }
}
