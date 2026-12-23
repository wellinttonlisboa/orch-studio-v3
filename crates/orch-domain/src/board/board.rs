//! [`Board`] aggregate.

use crate::project::ProjectId;

use super::card::Card;
use super::card_id::CardId;
use super::error::BoardError;

/// Kanban-style board scoped to a single project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    project_id: ProjectId,
    cards: Vec<Card>,
}

impl Board {
    /// Empty board for a project.
    #[must_use]
    pub fn new(project_id: ProjectId) -> Self {
        Self { project_id, cards: Vec::new() }
    }

    /// Owning project id.
    #[must_use]
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    /// Immutable card list.
    #[must_use]
    pub fn cards(&self) -> &[Card] {
        &self.cards
    }

    /// Adds a card when the id is unique on this board.
    pub fn add_card(&mut self, card: Card) -> Result<(), BoardError> {
        if self.cards.iter().any(|c| c.id() == card.id()) {
            return Err(BoardError::DuplicateCardId(card.id().as_str().to_owned()));
        }
        self.cards.push(card);
        Ok(())
    }

    /// Finds a card by id.
    #[must_use]
    pub fn card(&self, id: &CardId) -> Option<&Card> {
        self.cards.iter().find(|c| c.id() == id)
    }

    /// Finds a card mutably by id.
    pub fn card_mut(&mut self, id: &CardId) -> Option<&mut Card> {
        self.cards.iter_mut().find(|c| c.id() == id)
    }

    /// Removes a card when present.
    pub fn remove_card(&mut self, id: &CardId) -> Result<(), BoardError> {
        let len_before = self.cards.len();
        self.cards.retain(|c| c.id() != id);
        if self.cards.len() == len_before {
            return Err(BoardError::CardNotFound(id.as_str().to_owned()));
        }
        Ok(())
    }
}
