//! Stops the active agent CLI run for a board card.

use crate::board::ports::{AgentRunExecutor, AgentRunRegistry};
use crate::shared::ports::PortError;
use orch_domain::{AgentRunSnapshot, AgentRunStatus, CardId, ProjectId};

pub struct StopCardLiveRunQuery {
    pub project_id: String,
    pub card_id: String,
}

pub struct StopCardLiveRunOutput {
    pub snapshot: AgentRunSnapshot,
}

pub struct StopCardLiveRunHandler<'a> {
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> StopCardLiveRunHandler<'a> {
    #[must_use]
    pub const fn new(executor: &'a dyn AgentRunExecutor, runs: &'a dyn AgentRunRegistry) -> Self {
        Self { executor, runs }
    }

    pub async fn handle(
        &self,
        query: StopCardLiveRunQuery,
    ) -> Result<StopCardLiveRunOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let active = self
            .runs
            .active_for_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        self.executor.stop(active.id()).await?;
        let mut snapshot = self
            .executor
            .get_snapshot(active.id())
            .await?
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        snapshot.set_status(AgentRunStatus::Stopped);
        self.runs.upsert(&project_id, snapshot.clone()).await?;
        Ok(StopCardLiveRunOutput { snapshot })
    }
}
