//! [`TransitionCardStageHandler`].

use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;
use orch_domain::{Card, CardId, CardStage, ProjectId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionCardStageQuery {
    pub project_id: String,
    pub card_id: String,
    pub stage: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionCardStageOutput {
    /// The card in its new stage.
    pub card: Card,
    /// Stage the card left.
    pub from: CardStage,
}

/// Moves a card by hand. Delivering it is not a move: that closes the release.
pub struct TransitionCardStageHandler<'a> {
    boards: &'a dyn BoardRepository,
}

impl<'a> TransitionCardStageHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository) -> Self {
        Self { boards }
    }

    pub async fn handle(
        &self,
        query: TransitionCardStageQuery,
    ) -> Result<TransitionCardStageOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let stage = CardStage::from_work_token(&query.stage)
            .ok_or_else(|| PortError::Validation(format!("invalid stage: {}", query.stage)))?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let from = card.stage();
        card.step_to(stage).map_err(|e| PortError::Validation(e.to_string()))?;
        let updated = card.clone();
        edit.save().await?;
        Ok(TransitionCardStageOutput { card: updated, from })
    }
}
