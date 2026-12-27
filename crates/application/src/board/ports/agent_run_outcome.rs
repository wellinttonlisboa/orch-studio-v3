//! Agent CLI run completion payload and applier port.

use async_trait::async_trait;
use domain::{AgentRunRecord, Card, ProjectId};

use crate::shared::ports::PortError;

/// A run that ended by itself, well or not.
#[derive(Debug, Clone)]
pub struct AgentRunOutcome {
    /// Owning project.
    pub project_id: ProjectId,
    /// Card snapshot at run start.
    pub card: Card,
    /// The run and what it did.
    pub record: AgentRunRecord,
}

/// Applies what an agent answered to questions, artifacts, and journal.
#[async_trait]
pub trait AgentRunOutcomeApplier: Send + Sync {
    /// Persists side effects of a finished agent run.
    async fn apply(&self, outcome: &AgentRunOutcome) -> Result<(), PortError>;
}
