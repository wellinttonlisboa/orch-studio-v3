//! Runs of a card or of a conversation that ended.

use crate::agent_run::AgentRunSummary;
use crate::agent_run::ports::AgentRunHistory;
use crate::shared::ports::PortError;
use domain::{AgentRunOwner, ProjectId};

/// Which card.
pub struct ListAgentRunsQuery {
    pub project_id: String,
    pub owner: AgentRunOwner,
}

/// Newest first.
pub struct ListAgentRunsOutput {
    pub runs: Vec<AgentRunSummary>,
}

/// Lists the last runs of a card.
pub struct ListAgentRunsHandler<'a> {
    history: &'a dyn AgentRunHistory,
}

impl<'a> ListAgentRunsHandler<'a> {
    #[must_use]
    pub const fn new(history: &'a dyn AgentRunHistory) -> Self {
        Self { history }
    }

    pub async fn handle(
        &self,
        query: ListAgentRunsQuery,
    ) -> Result<ListAgentRunsOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        Ok(ListAgentRunsOutput { runs: self.history.list(&project_id, &query.owner).await? })
    }
}
