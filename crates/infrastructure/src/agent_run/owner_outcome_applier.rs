//! [`OwnerOutcomeApplier`].

use std::sync::Arc;

use application::agent_run::ports::{AgentRunOutcome, AgentRunOutcomeApplier};
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::AgentRunOwner;

/// Hands an outcome to who knows what the agent worked for.
pub struct OwnerOutcomeApplier {
    pub cards: Arc<dyn AgentRunOutcomeApplier>,
    pub conversations: Arc<dyn AgentRunOutcomeApplier>,
}

#[async_trait]
impl AgentRunOutcomeApplier for OwnerOutcomeApplier {
    async fn apply(&self, outcome: &AgentRunOutcome) -> Result<(), PortError> {
        match outcome.record.snapshot.owner() {
            AgentRunOwner::Card(_) => self.cards.apply(outcome).await,
            AgentRunOwner::Conversation(_) => self.conversations.apply(outcome).await,
        }
    }
}
