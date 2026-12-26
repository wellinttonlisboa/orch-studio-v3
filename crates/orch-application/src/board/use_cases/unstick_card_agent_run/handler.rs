//! Clears a stale with_agent status when no run is active.

use orch_domain::{CardId, CardStatus, ProjectId};

use super::output::UnstickCardAgentRunOutput;
use super::query::UnstickCardAgentRunQuery;
use crate::board::ports::{AgentRunRegistry, BoardRepository};
use crate::shared::ports::PortError;

/// Resets cards stuck in with_agent after restart or crashed runs.
pub struct UnstickCardAgentRunHandler<'a> {
    boards: &'a dyn BoardRepository,
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> UnstickCardAgentRunHandler<'a> {
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, runs: &'a dyn AgentRunRegistry) -> Self {
        Self { boards, runs }
    }

    pub async fn handle(
        &self,
        query: UnstickCardAgentRunQuery,
    ) -> Result<UnstickCardAgentRunOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.runs.active_for_card(&project_id, &card_id).await?.is_some() {
            return Err(PortError::Validation("card still has active run".to_owned()));
        }
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        if card.status() != CardStatus::WithAgent {
            return Err(PortError::Validation("card is not with_agent".to_owned()));
        }
        card.transition_to(CardStatus::WithYou)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let updated = card.clone();
        edit.save().await?;
        Ok(UnstickCardAgentRunOutput { card: updated })
    }
}
