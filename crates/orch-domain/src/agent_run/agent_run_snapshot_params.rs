//! Parameters for constructing an [`AgentRunSnapshot`].

use super::agent_run_id::AgentRunId;
use super::agent_run_status::AgentRunStatus;
use crate::board::{CardId, CardPhase};

/// Inputs required to build a new [`AgentRunSnapshot`].
#[derive(Debug, Clone, PartialEq)]
pub struct AgentRunSnapshotParams {
    /// Run identifier.
    pub id: AgentRunId,
    /// Owning card.
    pub card_id: CardId,
    /// Active phase.
    pub phase: CardPhase,
    /// Agent provider slug.
    pub provider_slug: String,
    /// Current status.
    pub status: AgentRunStatus,
    /// Input tokens counted so far.
    pub input_tokens: u64,
    /// Output tokens counted so far.
    pub output_tokens: u64,
    /// Estimated USD cost.
    pub estimated_cost_usd: f64,
    /// Current task label.
    pub current_task: String,
    /// Start timestamp (unix ms).
    pub started_at_unix_ms: u64,
}
