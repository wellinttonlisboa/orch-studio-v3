//! Subscribe to validated card run events.

use crate::board::ports::{AgentRunExecutor, AgentRunRegistry};
use crate::shared::ports::PortError;
use orch_domain::{AgentRunEvent, AgentRunId, CardId, ProjectId};
use tokio::sync::broadcast;

/// Opens a live event stream for a run on a card.
pub struct SubscribeCardRunEventsQuery {
    pub project_id: String,
    pub card_id: String,
    pub run_id: String,
}

/// Bounded receiver for agent run events.
pub struct SubscribeCardRunEventsOutput {
    pub receiver: broadcast::Receiver<AgentRunEvent>,
}

/// Validates run scope and subscribes to executor events.
pub struct SubscribeCardRunEventsHandler<'a> {
    runs: &'a dyn AgentRunRegistry,
    executor: &'a dyn AgentRunExecutor,
}

impl<'a> SubscribeCardRunEventsHandler<'a> {
    #[must_use]
    pub const fn new(runs: &'a dyn AgentRunRegistry, executor: &'a dyn AgentRunExecutor) -> Self {
        Self { runs, executor }
    }

    pub async fn handle(
        &self,
        query: SubscribeCardRunEventsQuery,
    ) -> Result<SubscribeCardRunEventsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let run_id =
            AgentRunId::new(query.run_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let snapshot = self
            .runs
            .get(&project_id, &run_id)
            .await?
            .ok_or_else(|| PortError::NotFound("run not found".to_owned()))?;
        if snapshot.card_id() != &card_id {
            return Err(PortError::NotFound("run not found".to_owned()));
        }
        let receiver = self.executor.subscribe(&run_id).await?;
        Ok(SubscribeCardRunEventsOutput { receiver })
    }
}
