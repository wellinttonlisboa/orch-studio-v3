//! [`PromoteCardToProductionHandler`].

use orch_domain::{CardId, CardPhase, CardStatus, HumanGate, ProjectId};

use super::output::PromoteCardToProductionOutput;
use super::query::PromoteCardToProductionQuery;
use crate::board::ports::{BoardRepository, CardRolloutStore};
use crate::shared::ports::PortError;

pub struct PromoteCardToProductionHandler<'a> {
    boards: &'a dyn BoardRepository,
    rollouts: &'a dyn CardRolloutStore,
}

impl<'a> PromoteCardToProductionHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, rollouts: &'a dyn CardRolloutStore) -> Self {
        Self { boards, rollouts }
    }

    pub async fn handle(
        &self,
        query: PromoteCardToProductionQuery,
    ) -> Result<PromoteCardToProductionOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let record = self.rollouts.load(&project_id, card, None).await?;
        record
            .ensure_homolog_promotion_ready()
            .map_err(|e| PortError::Validation(e.to_string()))?;
        if !card.flow_track().is_phase_active(CardPhase::Homolog) {
            return Err(PortError::Validation(
                "homolog phase is inactive for this card track".to_owned(),
            ));
        }
        card.approve_gate(HumanGate::HomologDeployValidate);
        card.set_phase(CardPhase::Production).map_err(|e| PortError::Validation(e.to_string()))?;
        if card.status() != CardStatus::WithAgent {
            card.transition_to(CardStatus::Staging)
                .or_else(|_| card.transition_to(CardStatus::WithYou))
                .map_err(|e| PortError::Validation(e.to_string()))?;
        }
        self.rollouts.save(&project_id, card, &record).await?;
        let saved = card.clone();
        edit.save().await?;
        Ok(PromoteCardToProductionOutput { card: saved, record })
    }
}
