//! Board transport contract.

use orch_domain::Board;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::card_dto::CardDto;

/// Kanban board on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct BoardDto {
    /// Owning project id.
    pub project_id: String,
    /// Cards on the board.
    pub cards: Vec<CardDto>,
}

impl From<Board> for BoardDto {
    fn from(value: Board) -> Self {
        Self {
            project_id: value.project_id().as_str().to_owned(),
            cards: value.cards().iter().map(CardDto::from).collect(),
        }
    }
}
