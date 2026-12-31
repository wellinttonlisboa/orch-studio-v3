//! Follow-up that waits for the agent of a card.

use domain::CardFollowUp;
use serde::{Deserialize, Serialize};
use specta::Type;

/// It goes when the agent of the card ends what it is doing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardFollowUpDto {
    /// Tells it from the others.
    pub id: String,
    /// What it says.
    pub content: String,
    /// CLI that answers it.
    pub provider_slug: String,
    /// Model, when the person picked one.
    pub model_id: Option<String>,
    /// Effort, when the person picked one.
    pub reasoning_effort: Option<String>,
}

impl From<CardFollowUp> for CardFollowUpDto {
    fn from(own: CardFollowUp) -> Self {
        Self {
            id: own.id().to_owned(),
            content: own.content().to_owned(),
            provider_slug: own.provider_slug().to_owned(),
            model_id: own.model_id().map(str::to_owned),
            reasoning_effort: own.reasoning_effort().map(str::to_owned),
        }
    }
}

/// Words that a person wrote for the agent of a card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct QueueCardFollowUpBody {
    /// What it says.
    pub content: String,
    /// CLI that answers it.
    pub provider_slug: String,
    /// Model, when the person picked one.
    pub model_id: Option<String>,
    /// Effort, when the person picked one.
    pub reasoning_effort: Option<String>,
}

/// New words for a follow-up that still waits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RewriteCardFollowUpBody {
    /// The new text.
    pub content: String,
}
