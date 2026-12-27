//! [`Agents`].

use std::sync::Mutex;

use application::agent_run::ports::{AgentRunExecutor, AgentRunSubscription, NewAgentRun};
use application::shared::ports::PortError;
use domain::{
    AgentRequestAnswer, AgentRunId, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus,
};

/// Writes down where the agents worked, and what they were asked.
#[derive(Default)]
pub struct Agents(pub Mutex<Vec<(String, String)>>);

#[async_trait::async_trait]
impl AgentRunExecutor for Agents {
    fn next_id(&self) -> Result<AgentRunId, PortError> {
        Ok(AgentRunId::new("run-1").expect("id"))
    }

    async fn start(&self, run: NewAgentRun) -> Result<AgentRunSnapshot, PortError> {
        let NewAgentRun { id, owner, stage, task, working_directory, .. } = run;
        let provider_slug = task.provider_slug.clone();
        self.0.lock().expect("lock").push((working_directory, task.prompt));
        Ok(AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id,
            owner,
            stage,
            provider_slug,
            status: AgentRunStatus::Completed,
            takes_answers: false,
            started_at_unix_ms: 1,
            finished_at_unix_ms: Some(1),
        }))
    }

    async fn subscribe(&self, _: &AgentRunId) -> Result<Option<AgentRunSubscription>, PortError> {
        Ok(None)
    }

    async fn answer(
        &self,
        _: &AgentRunId,
        _: &str,
        _: AgentRequestAnswer,
    ) -> Result<(), PortError> {
        Ok(())
    }

    async fn stop(&self, _: &AgentRunId) -> Result<(), PortError> {
        Ok(())
    }
}
