//! Agent CLI run completion payload and applier port.

use async_trait::async_trait;
use orch_domain::{AgentRunId, AgentRunStatus, Card, CardPhase, ProjectId};

use crate::shared::ports::PortError;

/// Captured stdout and metrics when an agent run finishes.
#[derive(Debug, Clone)]
pub struct AgentRunOutcome {
    /// Owning project.
    pub project_id: ProjectId,
    /// Card snapshot at run start.
    pub card: Card,
    /// Phase executed.
    pub phase: CardPhase,
    /// Provider slug.
    pub provider_slug: String,
    /// Run id.
    pub run_id: AgentRunId,
    /// Terminal run status (completed or failed).
    pub terminal_status: AgentRunStatus,
    /// Aggregated stdout text.
    pub stdout: String,
    /// Aggregated stderr text.
    pub stderr: String,
    /// Parsed input tokens.
    pub input_tokens: u64,
    /// Parsed output tokens.
    pub output_tokens: u64,
    /// Parsed estimated USD cost.
    pub estimated_cost_usd: f64,
    /// Failure detail when status is failed.
    pub failure_message: Option<String>,
    /// Run start (unix ms).
    pub started_at_unix_ms: u64,
    /// Run end (unix ms).
    pub finished_at_unix_ms: u64,
}

/// Applies parsed agent output to questions, artifacts, card status, and journal.
#[async_trait]
pub trait AgentRunOutcomeApplier: Send + Sync {
    /// Persists side effects of a finished agent run.
    async fn apply(&self, outcome: AgentRunOutcome) -> Result<(), PortError>;
}
