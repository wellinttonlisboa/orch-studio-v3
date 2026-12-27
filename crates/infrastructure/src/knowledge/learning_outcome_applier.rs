//! [`LearningOutcomeApplier`].

use std::sync::Arc;

use application::agent_run::ports::{AgentRunOutcome, AgentRunOutcomeApplier};
use application::agent_session::ports::AgentSessionRepository;
use application::knowledge::ports::{MemoryChoicesRepository, MemoryProposals, MemoryRepository};
use application::knowledge::services::Learning;
use application::shared::ports::{Clock, PortError};
use async_trait::async_trait;
use domain::{AgentRunOwner, AgentRunStatus, AgentSessionMessageRole};
use tracing::warn;

use super::learned_blocks::learned_blocks;

/// Takes what an agent learned out of its answer, after the answer did what it is for.
pub struct LearningOutcomeApplier {
    /// What the answer is for.
    pub inner: Arc<dyn AgentRunOutcomeApplier>,
    /// Tells which answers of a conversation were asked for this.
    pub sessions: Arc<dyn AgentSessionRepository>,
    /// What is known.
    pub memories: Arc<dyn MemoryRepository>,
    /// What waits for a person.
    pub proposals: Arc<dyn MemoryProposals>,
    /// What the person wants to happen.
    pub choices: Arc<dyn MemoryChoicesRepository>,
    /// The moment of now.
    pub clock: Arc<dyn Clock>,
}

impl LearningOutcomeApplier {
    async fn learn(&self, outcome: &AgentRunOutcome) -> Result<(), PortError> {
        let run = &outcome.record.snapshot;
        let learned = learned_blocks(&outcome.record.log.answer_text());
        if learned.is_empty() || run.status() != AgentRunStatus::Completed {
            return Ok(());
        }
        if let AgentRunOwner::Conversation(id) = run.owner() {
            let session = self.sessions.get(&outcome.project_id, id).await?;
            let asked = session.is_some_and(|own| {
                let mut all = own.messages().iter();
                all.any(|own| {
                    own.role() == AgentSessionMessageRole::Learn && own.run_id() == Some(run.id())
                })
            });
            if !asked {
                return Ok(());
            }
        }
        let learning = Learning {
            memories: self.memories.as_ref(),
            proposals: self.proposals.as_ref(),
            choices: self.choices.as_ref(),
            clock: self.clock.as_ref(),
        };
        learning.take(&outcome.project_id, run.owner(), learned).await
    }
}

#[async_trait]
impl AgentRunOutcomeApplier for LearningOutcomeApplier {
    async fn apply(&self, outcome: &AgentRunOutcome) -> Result<(), PortError> {
        self.inner.apply(outcome).await?;
        // The work is done, whatever happens to what was learned.
        if let Err(error) = self.learn(outcome).await {
            warn!(%error, "what an agent learned was not taken in");
        }
        Ok(())
    }
}
