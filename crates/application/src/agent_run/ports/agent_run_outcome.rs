//! Agent CLI run completion payload and applier port.

use async_trait::async_trait;
use domain::{AgentRunRecord, ProjectId};

use crate::shared::ports::PortError;

/// A run that ended by itself, well or not.
#[derive(Debug, Clone)]
pub struct AgentRunOutcome {
    /// Owning project.
    pub project_id: ProjectId,
    /// The run and what it did.
    pub record: AgentRunRecord,
}

/// Takes what an agent answered to the card or to the conversation that it works for.
#[async_trait]
pub trait AgentRunOutcomeApplier: Send + Sync {
    /// Persists side effects of a finished agent run.
    async fn apply(&self, outcome: &AgentRunOutcome) -> Result<(), PortError>;
}
