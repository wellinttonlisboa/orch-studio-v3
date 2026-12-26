use orch_domain::{CardId, CardPhase, CardStatus, HumanGate, ProjectId};

use super::output::ApproveCardGateOutput;
use super::query::ApproveCardGateQuery;
use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;

pub struct ApproveCardGateHandler<'a> {
    boards: &'a dyn BoardRepository,
}

impl<'a> ApproveCardGateHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository) -> Self {
        Self { boards }
    }

    pub async fn handle(
        &self,
        query: ApproveCardGateQuery,
    ) -> Result<ApproveCardGateOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let gate = parse_gate(&query.gate)?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        card.approve_gate(gate);
        advance_after_gate(card, gate)?;
        if card.status() != CardStatus::WithAgent {
            card.transition_to(CardStatus::Waiting)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        }
        let saved = card.clone();
        edit.save().await?;
        Ok(ApproveCardGateOutput { card: saved })
    }
}

fn parse_gate(raw: &str) -> Result<HumanGate, PortError> {
    HumanGate::from_str_token(raw)
        .ok_or_else(|| PortError::Validation(format!("invalid gate: {raw}")))
}

fn advance_after_gate(card: &mut orch_domain::Card, gate: HumanGate) -> Result<(), PortError> {
    let target_phase = match gate {
        HumanGate::Spec => Some(CardPhase::Analysis),
        HumanGate::Plan => Some(CardPhase::Prompts),
        HumanGate::Prompts => Some(CardPhase::Implement),
        HumanGate::Verdict => Some(CardPhase::Homolog),
        HumanGate::HomologDeployValidate | HumanGate::ProductionDeploy => None,
    };
    if let Some(phase) = target_phase
        && card.flow_track().is_phase_active(phase)
    {
        card.set_phase(phase).map_err(|e| PortError::Validation(e.to_string()))?;
    } else if gate == HumanGate::Spec {
        let next = card
            .flow_track()
            .next_active_phase(CardPhase::Specify)
            .ok_or_else(|| PortError::Validation("no phase after specify".to_owned()))?;
        card.set_phase(next).map_err(|e| PortError::Validation(e.to_string()))?;
    }
    Ok(())
}
