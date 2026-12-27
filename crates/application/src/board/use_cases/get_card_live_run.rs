//! Loads the active agent run snapshot for a board card.

use crate::agent_run::ports::AgentRunRegistry;
use crate::shared::ports::PortError;
use domain::{AgentRunOwner, AgentRunSnapshot, CardId, ProjectId};

pub struct GetCardLiveRunQuery {
    pub project_id: String,
    pub card_id: String,
}

pub struct GetCardLiveRunOutput {
    pub snapshot: Option<AgentRunSnapshot>,
}

pub struct GetCardLiveRunHandler<'a> {
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> GetCardLiveRunHandler<'a> {
    #[must_use]
    pub const fn new(runs: &'a dyn AgentRunRegistry) -> Self {
        Self { runs }
    }

    pub async fn handle(
        &self,
        query: GetCardLiveRunQuery,
    ) -> Result<GetCardLiveRunOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let snapshot = self.runs.active(&project_id, &AgentRunOwner::Card(card_id)).await?;
        Ok(GetCardLiveRunOutput { snapshot })
    }
}
