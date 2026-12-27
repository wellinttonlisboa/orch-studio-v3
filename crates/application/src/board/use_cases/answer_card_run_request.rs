//! Answers an agent that waits in the middle of a run of a card.

use crate::board::ports::{AgentRunExecutor, AgentRunRegistry};
use crate::shared::ports::PortError;
use domain::{AgentRequestAnswer, AgentRunId, CardId, ProjectId};

/// What the person says, and to what.
pub struct AnswerCardRunRequestQuery {
    pub project_id: String,
    pub card_id: String,
    pub run_id: String,
    /// The item that waits.
    pub item_id: String,
    pub answer: AgentRequestAnswer,
}

/// Checks that the run belongs to the card before its agent hears the answer.
pub struct AnswerCardRunRequestHandler<'a> {
    executor: &'a dyn AgentRunExecutor,
    runs: &'a dyn AgentRunRegistry,
}

impl<'a> AnswerCardRunRequestHandler<'a> {
    #[must_use]
    pub const fn new(executor: &'a dyn AgentRunExecutor, runs: &'a dyn AgentRunRegistry) -> Self {
        Self { executor, runs }
    }

    pub async fn handle(&self, query: AnswerCardRunRequestQuery) -> Result<(), PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let run_id = AgentRunId::new(query.run_id).map_err(PortError::rejected)?;
        self.runs
            .get(&project_id, &run_id)
            .await?
            .filter(|run| run.card_id() == &card_id)
            .ok_or_else(|| PortError::missing("agent.run_not_found", ""))?;
        self.executor.answer(&run_id, &query.item_id, query.answer).await
    }
}
