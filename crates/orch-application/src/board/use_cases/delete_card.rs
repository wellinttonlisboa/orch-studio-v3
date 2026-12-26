//! [`DeleteCardHandler`].

use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;
use orch_domain::{CardId, ProjectId};

/// Deletes a card.
pub struct DeleteCardQuery {
    pub project_id: String,
    pub card_id: String,
}

/// Removes a card from the board.
pub struct DeleteCardHandler<'a> {
    boards: &'a dyn BoardRepository,
}

impl<'a> DeleteCardHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository) -> Self {
        Self { boards }
    }

    pub async fn handle(&self, query: DeleteCardQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut edit = self.boards.edit(&project_id).await?;
        edit.board_mut().remove_card(&card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        edit.save().await
    }
}
