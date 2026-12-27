//! Outbound port to spawn agent CLI processes for card stages.

use async_trait::async_trait;
use domain::{
    AgentRequestAnswer, AgentRunEvent, AgentRunId, AgentRunRecord, AgentRunSnapshot, AgentTask,
    Card, CardStage, ProjectId,
};
use tokio::sync::broadcast;

use crate::shared::ports::PortError;

/// A run that is happening: what it did until now, and what it does from now on.
pub struct AgentRunSubscription {
    /// Until now.
    pub record: AgentRunRecord,
    /// From now on, with nothing missing in between.
    pub events: broadcast::Receiver<AgentRunEvent>,
}

/// Launches and controls per-card agent CLI runs.
#[async_trait]
pub trait AgentRunExecutor: Send + Sync {
    /// Runs `task` in `working_directory` for the given stage, within the ceiling it carries.
    /// The run is in the [`super::AgentRunRegistry`] before this returns. When it ends, its
    /// outcome is recorded there and in the [`super::AgentRunHistory`].
    async fn start(
        &self,
        project_id: &ProjectId,
        card: &Card,
        stage: CardStage,
        working_directory: &str,
        task: AgentTask,
    ) -> Result<AgentRunSnapshot, PortError>;

    /// Follows a run, or nothing when it already ended.
    async fn subscribe(
        &self,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunSubscription>, PortError>;

    /// Gives the answer of a person to the item of a run that waits for it. The agent goes on.
    async fn answer(
        &self,
        run_id: &AgentRunId,
        item_id: &str,
        answer: AgentRequestAnswer,
    ) -> Result<(), PortError>;

    /// Requests cancellation of a running process.
    async fn stop(&self, run_id: &AgentRunId) -> Result<(), PortError>;
}
