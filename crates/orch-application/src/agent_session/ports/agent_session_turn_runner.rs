//! [`AgentSessionTurnRunner`] invokes provider CLIs.

use async_trait::async_trait;
use orch_domain::{AgentSessionId, AgentTask, ProjectPath};

use crate::shared::ports::PortError;

use super::agent_session_turn_outcome::AgentSessionTurnOutcome;

/// Runs one assistant turn for a free-form session (argv spawn, never shell `-c`).
#[async_trait]
pub trait AgentSessionTurnRunner: Send + Sync {
    /// Requests cancellation of an in-flight turn when supported.
    async fn stop_turn(&self, session_id: &AgentSessionId);

    /// Runs one turn without a terminal, within the ceiling the task carries.
    async fn run_turn(
        &self,
        session_id: &AgentSessionId,
        project_path: &ProjectPath,
        task: AgentTask,
    ) -> Result<AgentSessionTurnOutcome, PortError>;
}
