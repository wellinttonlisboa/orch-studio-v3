//! [`AgentRunSnapshot`] — live run metrics and labels.

use super::agent_run_id::AgentRunId;
use super::agent_run_status::AgentRunStatus;
use crate::board::{CardId, CardPhase};

/// Point-in-time agent run state for UI and APIs.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentRunSnapshot {
    id: AgentRunId,
    card_id: CardId,
    phase: CardPhase,
    provider_slug: String,
    status: AgentRunStatus,
    input_tokens: u64,
    output_tokens: u64,
    estimated_cost_usd: f64,
    current_task: String,
    started_at_unix_ms: u64,
}

impl AgentRunSnapshot {
    /// Creates a snapshot.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn new(
        id: AgentRunId,
        card_id: CardId,
        phase: CardPhase,
        provider_slug: impl Into<String>,
        status: AgentRunStatus,
        input_tokens: u64,
        output_tokens: u64,
        estimated_cost_usd: f64,
        current_task: impl Into<String>,
        started_at_unix_ms: u64,
    ) -> Self {
        Self {
            id,
            card_id,
            phase,
            provider_slug: provider_slug.into(),
            status,
            input_tokens,
            output_tokens,
            estimated_cost_usd,
            current_task: current_task.into(),
            started_at_unix_ms,
        }
    }

    /// Run id.
    #[must_use]
    pub fn id(&self) -> &AgentRunId {
        &self.id
    }

    /// Card id.
    #[must_use]
    pub fn card_id(&self) -> &CardId {
        &self.card_id
    }

    /// Active phase.
    #[must_use]
    pub const fn phase(&self) -> CardPhase {
        self.phase
    }

    /// Provider slug.
    #[must_use]
    pub fn provider_slug(&self) -> &str {
        &self.provider_slug
    }

    /// Status.
    #[must_use]
    pub const fn status(&self) -> AgentRunStatus {
        self.status
    }

    /// Input tokens counted so far.
    #[must_use]
    pub const fn input_tokens(&self) -> u64 {
        self.input_tokens
    }

    /// Output tokens counted so far.
    #[must_use]
    pub const fn output_tokens(&self) -> u64 {
        self.output_tokens
    }

    /// Estimated USD cost.
    #[must_use]
    pub const fn estimated_cost_usd(&self) -> f64 {
        self.estimated_cost_usd
    }

    /// Current task label.
    #[must_use]
    pub fn current_task(&self) -> &str {
        &self.current_task
    }

    /// Start timestamp (unix ms).
    #[must_use]
    pub const fn started_at_unix_ms(&self) -> u64 {
        self.started_at_unix_ms
    }

    /// Updates metrics and optional task label.
    pub fn apply_metrics(&mut self, input: u64, output: u64, cost_usd: f64, task: Option<&str>) {
        self.input_tokens = input;
        self.output_tokens = output;
        self.estimated_cost_usd = cost_usd;
        if let Some(task) = task {
            task.clone_into(&mut self.current_task);
        }
    }

    /// Sets terminal status.
    pub fn set_status(&mut self, status: AgentRunStatus) {
        self.status = status;
    }
}
