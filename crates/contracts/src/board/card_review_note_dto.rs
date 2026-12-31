//! Inline review note of a card worktree.

use domain::CardReviewNote;
use serde::{Deserialize, Serialize};
use specta::Type;

/// An inline review note anchored to a line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardReviewNoteDto {
    /// Tells it from the others.
    pub id: String,
    /// File in the worktree.
    pub path: String,
    /// Line the note is anchored to.
    pub line: u32,
    /// What it says.
    pub content: String,
    /// Whether a person marked it resolved.
    pub resolved: bool,
}

impl From<CardReviewNote> for CardReviewNoteDto {
    fn from(own: CardReviewNote) -> Self {
        Self {
            id: own.id().to_owned(),
            path: own.path().to_owned(),
            line: own.line(),
            content: own.content().to_owned(),
            resolved: own.resolved(),
        }
    }
}

/// Words that a person wrote on a worktree line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AddCardReviewNoteBody {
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

/// The note and the follow-up that was queued.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AddCardReviewNoteDto {
    /// The note.
    pub note: CardReviewNoteDto,
    /// Follow-up id queued for the agent.
    pub follow_up_id: String,
}
