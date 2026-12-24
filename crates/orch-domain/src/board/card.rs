//! [`Card`] entity.

use super::card_id::CardId;
use super::card_status::CardStatus;
use super::card_status_transition::allows_card_status_transition;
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
        if !allows_card_status_transition(self.status, next) {
            return Err(BoardError::InvalidCardStatusTransition {
                from: self.status.as_str(),
                to: next.as_str(),
            });
        }
        self.status = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::CardStatus::{Backlog, Blocked, Done, InProgress, Staging};

    #[test]
    fn rehydrate_preserves_terminal_status_without_transition_rules() {
        let card =
            Card::restore(CardId::new("c1").expect("id"), "Ship", "detail", Done).expect("restore");
        assert_eq!(card.status(), Done);
    }

    #[test]
    fn live_moves_follow_workflow_edges() {
        let mut card = Card::new(CardId::new("c2").expect("id"), "Flow").expect("new");
        card.transition_to(InProgress).expect("in progress");
        card.transition_to(Staging).expect("staging");
        card.transition_to(Done).expect("done");
        assert_eq!(card.status(), Done);
        card.transition_to(Staging).expect("reopen to staging");
        assert!(card.transition_to(Backlog).is_err());
        let mut fresh = Card::new(CardId::new("c3").expect("id"), "Blocked path").expect("new");
        assert!(fresh.transition_to(Blocked).is_ok());
        assert_eq!(fresh.status(), Blocked);
        fresh.transition_to(Backlog).expect("back to backlog");
        assert_eq!(fresh.status(), Backlog);
    }
}
