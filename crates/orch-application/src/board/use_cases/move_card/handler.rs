//! [`MoveCardHandler`].

use orch_domain::{CardId, CardStatus, FlowError, ProjectId, gate_for_status_transition};

use super::query::MoveCardQuery;
use crate::board::ports::BoardRepository;
use crate::flow::use_cases::evaluate_card_gates::{
    EvaluateCardGatesHandler, EvaluateCardGatesQuery,
};
use crate::shared::ports::PortError;

/// Transitions card status on the board.
pub struct MoveCardHandler<'a> {
    boards: &'a dyn BoardRepository,
    gates: EvaluateCardGatesHandler<'a>,
}

impl<'a> MoveCardHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, gates: EvaluateCardGatesHandler<'a>) -> Self {
        Self { boards, gates }
    }

    pub async fn handle(&self, query: MoveCardQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id.clone())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id.clone()).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let status = CardStatus::from_str_token(&query.status)
            .ok_or_else(|| PortError::Validation("invalid card status".to_owned()))?;
        if let Some(gate) = gate_for_status_transition(card.status(), status)
            && !query.force_override
        {
            let evaluation = self
                .gates
                .handle(EvaluateCardGatesQuery {
                    project_id: query.project_id,
                    card_id: query.card_id,
                    gate: gate.as_str().to_owned(),
                })
                .await?
                .evaluation;
            if !evaluation.allowed() {
                return Err(PortError::Validation(FlowError::GateBlocked.to_string()));
            }
        }
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        card.transition_to(status).map_err(|e| PortError::Validation(e.to_string()))?;
        edit.save().await
    }
}
