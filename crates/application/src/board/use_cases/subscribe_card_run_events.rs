//! Subscribe to validated card run events.

use crate::board::ports::{AgentRunExecutor, AgentRunRegistry, AgentRunSubscription};
use crate::shared::ports::PortError;
use domain::{AgentRunId, CardId, ProjectId};

/// Opens a live event stream for a run on a card.
pub struct SubscribeCardRunEventsQuery {
    pub project_id: String,
    pub card_id: String,
    pub run_id: String,
}

/// The run so far and its events.
pub struct SubscribeCardRunEventsOutput {
    pub subscription: AgentRunSubscription,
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
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let run_id = AgentRunId::new(query.run_id).map_err(PortError::rejected)?;
        let snapshot = self
            .runs
            .get(&project_id, &run_id)
            .await?
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        if snapshot.card_id() != &card_id {
            return Err(PortError::missing("agent.run_not_found", ""));
        }
        let subscription = self
            .executor
            .subscribe(&run_id)
            .await?
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        Ok(SubscribeCardRunEventsOutput { subscription })
    }
}
