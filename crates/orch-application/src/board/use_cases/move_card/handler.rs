//! [`MoveCardHandler`].

use orch_domain::{CardId, CardStatus, ProjectId};

use super::query::MoveCardQuery;
use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;

/// Transitions card status on the board.
pub struct MoveCardHandler<'a> {
    boards: &'a dyn BoardRepository,
}

impl<'a> MoveCardHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository) -> Self {
        Self { boards }
    }

    pub async fn handle(&self, query: MoveCardQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut board = self.boards.load(&project_id).await?;
        let card = board
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let status = CardStatus::from_str_token(&query.status)
            .ok_or_else(|| PortError::Validation("invalid card status".to_owned()))?;
        card.transition_to(status).map_err(|e| PortError::Validation(e.to_string()))?;
        self.boards.save(&board).await
    }
}
