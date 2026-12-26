//! Outbound port to spawn agent CLI processes for card phases.

use async_trait::async_trait;
use orch_domain::{
    AgentRunEvent, AgentRunId, AgentRunSnapshot, AgentTask, Card, CardPhase, ProjectId,
};

use crate::shared::ports::PortError;

/// Launches and controls per-card agent CLI runs.
#[async_trait]
pub trait AgentRunExecutor: Send + Sync {
    /// Runs `task` in `working_directory` for the given phase, within the ceiling it carries.
    async fn start(
        &self,
        project_id: &ProjectId,
        card: &Card,
        phase: CardPhase,
        working_directory: &str,
        task: AgentTask,
    ) -> Result<AgentRunSnapshot, PortError>;

    /// Bounded broadcast receiver for live events.
    async fn subscribe(
        &self,
        run_id: &AgentRunId,
    ) -> Result<tokio::sync::broadcast::Receiver<AgentRunEvent>, PortError>;

    /// Returns the latest snapshot for a run.
    async fn get_snapshot(
        &self,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunSnapshot>, PortError>;

    /// Requests cancellation of a running process.
    async fn stop(&self, run_id: &AgentRunId) -> Result<(), PortError>;
}
