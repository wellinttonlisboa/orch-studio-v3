//! [`DeleteCardHandler`].

use orch_domain::{CardId, ProjectId};

use super::query::DeleteCardQuery;
use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;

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
        let mut board = self.boards.load(&project_id).await?;
        board.remove_card(&card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.boards.save(&board).await
    }
}
