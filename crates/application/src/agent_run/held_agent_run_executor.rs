//! [`HeldAgentRunExecutor`].

use std::sync::Arc;

use async_trait::async_trait;
use domain::{AgentRequestAnswer, AgentRunId, AgentRunSnapshot};

use super::ports::{AgentRunExecutor, AgentRunSubscription, NewAgentRun};
use crate::shared::ports::PortError;
use crate::system::Closing;

/// Starts nothing while the app waits to close. What is happening goes on as before.
pub struct HeldAgentRunExecutor {
    executor: Arc<dyn AgentRunExecutor>,
    closing: Arc<Closing>,
}

impl HeldAgentRunExecutor {
    /// Holds an executor.
    #[must_use]
    pub const fn new(executor: Arc<dyn AgentRunExecutor>, closing: Arc<Closing>) -> Self {
        Self { executor, closing }
    }
}

#[async_trait]
impl AgentRunExecutor for HeldAgentRunExecutor {
    /// Who starts a run asks for its id first, before anything is written.
    fn next_id(&self) -> Result<AgentRunId, PortError> {
        if self.closing.is_near() {
            return Err(PortError::Refused { code: "app.closing", subject: String::new() });
        }
        self.executor.next_id()
    }

    async fn start(&self, run: NewAgentRun) -> Result<AgentRunSnapshot, PortError> {
        self.executor.start(run).await
    }

    async fn subscribe(
        &self,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunSubscription>, PortError> {
        self.executor.subscribe(run_id).await
    }

    async fn answer(
        &self,
        run_id: &AgentRunId,
        item_id: &str,
        answer: AgentRequestAnswer,
    ) -> Result<(), PortError> {
        self.executor.answer(run_id, item_id, answer).await
    }

    async fn stop(&self, run_id: &AgentRunId) -> Result<(), PortError> {
        self.executor.stop(run_id).await
    }
}
