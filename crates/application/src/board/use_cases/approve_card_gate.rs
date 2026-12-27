//! [`ApproveCardGateHandler`].

use crate::board::CardStageChange;
use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;
use domain::{Card, CardId, HumanGate, ProjectId};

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

/// Records the approval of a gate. It may take the card to its next stage.
pub struct ApproveCardGateHandler<'a> {
    boards: &'a dyn BoardRepository,
    change: CardStageChange<'a>,
}

impl<'a> ApproveCardGateHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, change: CardStageChange<'a>) -> Self {
        Self { boards, change }
    }

    pub async fn handle(
        &self,
        query: ApproveCardGateQuery,
    ) -> Result<ApproveCardGateOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let gate = parse_gate(&query.gate)?;
        let missing = || PortError::missing("card.not_found", "");
        let mut trial =
            self.boards.load(&project_id).await?.card(&card_id).cloned().ok_or_else(missing)?;
        if gate.stage().is_none() {
            let subject = trial.title().to_owned();
            return Err(PortError::Refused { code: DECIDED_IN_ROLLOUT, subject });
        }
        let now = trial.stage();
        trial.approve_gate(gate);
        if trial.stage() != now {
            self.change.before(&project_id, &card_id, trial.stage()).await?;
        }
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit.board_mut().card_mut(&card_id).ok_or_else(missing)?;
        let from = card.stage();
        card.approve_gate(gate);
        let saved = card.clone();
        edit.save().await?;
        self.change.after(&project_id, &saved, from).await;
        Ok(ApproveCardGateOutput { card: saved })
    }
}

fn parse_gate(raw: &str) -> Result<HumanGate, PortError> {
    HumanGate::from_str_token(raw)
        .ok_or_else(|| PortError::invalid("request.invalid_value", raw.to_string()))
}
