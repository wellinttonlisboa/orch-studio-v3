//! [`TransitionCardJourneyStepHandler`].

use orch_domain::{CardId, CardJourneyStep, ProjectId, transition_card_journey_step};

use super::output::TransitionCardJourneyStepOutput;
use super::query::TransitionCardJourneyStepQuery;
use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;

pub struct TransitionCardJourneyStepHandler<'a> {
    boards: &'a dyn BoardRepository,
}

impl<'a> TransitionCardJourneyStepHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository) -> Self {
        Self { boards }
    }

    pub async fn handle(
        &self,
        query: TransitionCardJourneyStepQuery,
    ) -> Result<TransitionCardJourneyStepOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let step = CardJourneyStep::from_str_token(&query.step).ok_or_else(|| {
            PortError::Validation(format!("invalid journey step: {}", query.step))
        })?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        transition_card_journey_step(card, step, query.reopen)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let updated = card.clone();
        edit.save().await?;
        Ok(TransitionCardJourneyStepOutput { card: updated })
    }
}
