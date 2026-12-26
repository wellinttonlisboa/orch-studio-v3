//! [`ApproveCardGateHandler`].

use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;
use orch_domain::{Card, CardId, HumanGate, ProjectId};

pub struct ApproveCardGateQuery {
    pub project_id: String,
    pub card_id: String,
    pub gate: String,
}

pub struct ApproveCardGateOutput {
    pub card: Card,
}

/// Code of a decision taken in the rollout, which checks the environments first.
const DECIDED_IN_ROLLOUT: &str = "card.gate_decided_in_rollout";

/// Records the approval of a gate.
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
        if gate.stage().is_none() {
            let subject = card.title().to_owned();
            return Err(PortError::Refused { code: DECIDED_IN_ROLLOUT, subject });
        }
        card.approve_gate(gate);
        let saved = card.clone();
        edit.save().await?;
        Ok(ApproveCardGateOutput { card: saved })
    }
}

fn parse_gate(raw: &str) -> Result<HumanGate, PortError> {
    HumanGate::from_str_token(raw)
        .ok_or_else(|| PortError::Validation(format!("invalid gate: {raw}")))
}
