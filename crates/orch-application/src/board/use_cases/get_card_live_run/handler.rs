use orch_domain::{CardId, ProjectId};

use super::output::GetCardLiveRunOutput;
use super::query::GetCardLiveRunQuery;
use crate::board::ports::AgentRunRegistry;
use crate::shared::ports::PortError;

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
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let snapshot = self.runs.active_for_card(&project_id, &card_id).await?;
        Ok(GetCardLiveRunOutput { snapshot })
    }
}
