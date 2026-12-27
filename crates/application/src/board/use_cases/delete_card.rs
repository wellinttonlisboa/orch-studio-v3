//! [`DeleteCardHandler`].

use crate::board::ports::BoardRepository;
use crate::issue::ports::CardIssueRepository;
use crate::shared::ports::PortError;
use domain::{CardId, ProjectId};

/// Deletes a card.
pub struct DeleteCardQuery {
    pub project_id: String,
    pub card_id: String,
}

/// Removes a card from the board.
pub struct DeleteCardHandler<'a> {
    boards: &'a dyn BoardRepository,
    card_issues: &'a dyn CardIssueRepository,
}

impl<'a> DeleteCardHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        card_issues: &'a dyn CardIssueRepository,
    ) -> Self {
        Self { boards, card_issues }
    }

    pub async fn handle(&self, query: DeleteCardQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let mut edit = self.boards.edit(&project_id).await?;
        edit.board_mut().remove_card(&card_id).map_err(PortError::rejected)?;
        edit.save().await?;
        self.card_issues.forget(&project_id, &card_id).await
    }
}
