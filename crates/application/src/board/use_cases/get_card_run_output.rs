//! What an agent did in one run of a card.

use crate::board::ports::AgentRunHistory;
use crate::shared::ports::PortError;
use domain::{AgentRunId, AgentRunRecord, CardId, ProjectId};

/// Which run.
pub struct GetCardRunOutputQuery {
    pub project_id: String,
    pub card_id: String,
    pub run_id: String,
}

/// The run and all that it did.
pub struct GetCardRunOutputOutput {
    pub record: AgentRunRecord,
}

/// Reads a run that ended. One that is happening is followed by its events.
pub struct GetCardRunOutputHandler<'a> {
    history: &'a dyn AgentRunHistory,
}

impl<'a> GetCardRunOutputHandler<'a> {
    #[must_use]
    pub const fn new(history: &'a dyn AgentRunHistory) -> Self {
        Self { history }
    }

    pub async fn handle(
        &self,
        query: GetCardRunOutputQuery,
    ) -> Result<GetCardRunOutputOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let run_id = AgentRunId::new(query.run_id).map_err(PortError::rejected)?;
        let record = self
            .history
            .find(&project_id, &run_id)
            .await?
            .filter(|record| record.snapshot.card_id() == &card_id)
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        Ok(GetCardRunOutputOutput { record })
    }
}
