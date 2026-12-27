//! Follows a run that is happening.

use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, AgentRunSubscription};
use crate::shared::ports::PortError;
use domain::{AgentRunId, ProjectId};

/// Opens a live event stream for a run on a card.
pub struct SubscribeAgentRunQuery {
    pub project_id: String,
    pub run_id: String,
}

/// The run so far and its events.
pub struct SubscribeAgentRunOutput {
    pub subscription: AgentRunSubscription,
}

/// Validates run scope and subscribes to executor events.
pub struct SubscribeAgentRunHandler<'a> {
    runs: &'a dyn AgentRunRegistry,
    executor: &'a dyn AgentRunExecutor,
}

impl<'a> SubscribeAgentRunHandler<'a> {
    #[must_use]
    pub const fn new(runs: &'a dyn AgentRunRegistry, executor: &'a dyn AgentRunExecutor) -> Self {
        Self { runs, executor }
    }

    pub async fn handle(
        &self,
        query: SubscribeAgentRunQuery,
    ) -> Result<SubscribeAgentRunOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let run_id = AgentRunId::new(query.run_id).map_err(PortError::rejected)?;
        self.runs
            .get(&project_id, &run_id)
            .await?
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        let subscription = self
            .executor
            .subscribe(&run_id)
            .await?
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        Ok(SubscribeAgentRunOutput { subscription })
    }
}
