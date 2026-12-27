//! What an agent did in one run.

use crate::agent_run::ports::AgentRunHistory;
use crate::shared::ports::PortError;
use domain::{AgentRunId, AgentRunRecord, ProjectId};

/// Which run.
pub struct GetAgentRunOutputQuery {
    pub project_id: String,
    pub run_id: String,
}

/// The run and all that it did.
pub struct GetAgentRunOutputOutput {
    pub record: AgentRunRecord,
}

/// Reads a run that ended. One that is happening is followed by its events.
pub struct GetAgentRunOutputHandler<'a> {
    history: &'a dyn AgentRunHistory,
}

impl<'a> GetAgentRunOutputHandler<'a> {
    #[must_use]
    pub const fn new(history: &'a dyn AgentRunHistory) -> Self {
        Self { history }
    }

    pub async fn handle(
        &self,
        query: GetAgentRunOutputQuery,
    ) -> Result<GetAgentRunOutputOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let run_id = AgentRunId::new(query.run_id).map_err(PortError::rejected)?;
        let record = self
            .history
            .find(&project_id, &run_id)
            .await?
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        Ok(GetAgentRunOutputOutput { record })
    }
}
