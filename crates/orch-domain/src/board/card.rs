//! [`Card`] entity.

use super::card_id::CardId;
use super::card_status::CardStatus;
use super::error::BoardError;

/// Work item on a project board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    id: CardId,
    title: String,
    description: String,
    status: CardStatus,
}

impl Card {
    /// Creates a backlog card.
    pub fn new(id: CardId, title: impl Into<String>) -> Result<Self, BoardError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(BoardError::InvalidCardTitle(title));
        }
        Ok(Self { id, title, description: String::new(), status: CardStatus::Backlog })
    }

    /// Rehydrates a stored card.
    pub fn restore(
        id: CardId,
        title: impl Into<String>,
        description: impl Into<String>,
        status: CardStatus,
    ) -> Result<Self, BoardError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(BoardError::InvalidCardTitle(title));
        }
        Ok(Self { id, title, description: description.into(), status })
    }

    /// Card identifier.
    #[must_use]
    pub fn id(&self) -> &CardId {
        &self.id
    }

    /// Title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Optional longer description for guardrails and detail UI.
    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Status.
    #[must_use]
    pub const fn status(&self) -> CardStatus {
        self.status
    }

    /// Renames the card title.
    pub fn rename(&mut self, title: impl Into<String>) -> Result<(), BoardError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(BoardError::InvalidCardTitle(title));
        }
        self.title = title;
        Ok(())
    }

    /// Updates card description (may be empty).
    pub fn set_description(&mut self, description: impl Into<String>) {
        self.description = description.into();
    }

    /// Applies an allowed transition.
    pub fn transition_to(&mut self, next: CardStatus) -> Result<(), BoardError> {
        if self.status == CardStatus::Done {
            return Err(BoardError::InvalidCardStatusTransition {
                from: self.status.as_str(),
                to: next.as_str(),
            });
        }
        if self.status == CardStatus::Backlog
            && matches!(next, CardStatus::Blocked | CardStatus::Done)
        {
            return Err(BoardError::InvalidCardStatusTransition {
                from: self.status.as_str(),
                to: next.as_str(),
            });
        }
        self.status = next;
        Ok(())
    }
}
