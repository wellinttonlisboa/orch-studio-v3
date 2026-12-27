//! Answers an agent that waits in the middle of its work.

use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry};
use crate::shared::ports::PortError;
use domain::{AgentRequestAnswer, AgentRunId, ProjectId};

/// What the person says, and to what.
pub struct AnswerAgentRunQuery {
    pub project_id: String,
    pub run_id: String,
    /// The item that waits.
    pub item_id: String,
    pub answer: AgentRequestAnswer,
}

/// Checks that the run belongs to the project before its agent hears the answer.
pub struct AnswerAgentRunHandler<'a> {
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> AnswerAgentRunHandler<'a> {
    #[must_use]
    pub const fn new(executor: &'a dyn AgentRunExecutor, runs: &'a dyn AgentRunRegistry) -> Self {
        Self { executor, runs }
    }

    pub async fn handle(&self, query: AnswerAgentRunQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let run_id = AgentRunId::new(query.run_id).map_err(PortError::rejected)?;
        self.runs
            .get(&project_id, &run_id)
            .await?
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        self.executor.answer(&run_id, &query.item_id, query.answer).await
    }
}
