//! [`CompleteCardReleaseHandler`].

use orch_domain::{CardId, CardPhase, CardStatus, CardType, HumanGate, ProjectId};

use super::output::CompleteCardReleaseOutput;
use super::query::CompleteCardReleaseQuery;
use crate::board::ports::{BoardRepository, CardRolloutStore};
use crate::shared::ports::PortError;

pub struct CompleteCardReleaseHandler<'a> {
    boards: &'a dyn BoardRepository,
    rollouts: &'a dyn CardRolloutStore,
}

impl<'a> CompleteCardReleaseHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, rollouts: &'a dyn CardRolloutStore) -> Self {
        Self { boards, rollouts }
    }

    pub async fn handle(
        &self,
        query: CompleteCardReleaseQuery,
    ) -> Result<CompleteCardReleaseOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let mut record = self.rollouts.load(&project_id, card, None).await?;
        record
            .ensure_production_release_ready()
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let needs_postmortem = card.card_type() == CardType::Hotfix;
        let summary = query.postmortem_summary.unwrap_or_else(|| {
            "Hotfix released to production. Capture incident timeline and prevention actions."
                .to_owned()
        });
        record.mark_release_generated(needs_postmortem);
        record.mark_production_verified();
        let postmortem_ref = if needs_postmortem { Some(summary.as_str()) } else { None };
        self.rollouts.write_release_artifacts(&project_id, card, &record, postmortem_ref).await?;
        self.rollouts.save(&project_id, card, &record).await?;
        if card.flow_track().is_phase_active(CardPhase::Production)
            && card.phase() != CardPhase::Production
        {
            card.set_phase(CardPhase::Production)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        }
        card.approve_gate(HumanGate::ProductionDeploy);
        card.transition_to(CardStatus::Done).map_err(|e| PortError::Validation(e.to_string()))?;
        let saved = card.clone();
        edit.save().await?;
        Ok(CompleteCardReleaseOutput { card: saved, record })
    }
}
