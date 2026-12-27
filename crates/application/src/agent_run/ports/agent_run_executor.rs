//! Outbound port to start agent CLIs and to talk with them.

use async_trait::async_trait;
use domain::{
    AgentRequestAnswer, AgentRunEvent, AgentRunId, AgentRunOwner, AgentRunRecord, AgentRunSnapshot,
    AgentTask, CardStage, ProjectId,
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

/// A run to start.
pub struct NewAgentRun {
    /// Id that it will have.
    pub id: AgentRunId,
    pub project_id: ProjectId,
    /// What the agent works for.
    pub owner: AgentRunOwner,
    /// Stage of the card, when it is for one.
    pub stage: Option<CardStage>,
    pub working_directory: String,
    pub task: AgentTask,
}

/// Launches and controls agent CLI runs.
#[async_trait]
pub trait AgentRunExecutor: Send + Sync {
    /// An id that no other run has.
    fn next_id(&self) -> Result<AgentRunId, PortError>;

    /// Starts a run within the ceiling that its task carries. The run is in the [`super::AgentRunRegistry`] before this returns. When it ends, its
    /// outcome is recorded there and in the [`super::AgentRunHistory`].
    async fn start(&self, run: NewAgentRun) -> Result<AgentRunSnapshot, PortError>;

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
