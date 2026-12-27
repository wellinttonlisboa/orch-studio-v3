//! Parameters for constructing an [`AgentRunSnapshot`].

use super::agent_run_id::AgentRunId;
use super::agent_run_status::AgentRunStatus;
use crate::board::{CardId, CardStage};

/// Inputs required to build a new [`AgentRunSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRunSnapshotParams {
    /// Run identifier.
    pub id: AgentRunId,
    /// Owning card.
    pub card_id: CardId,
    /// Active stage.
    pub stage: CardStage,
    /// Agent provider slug.
    pub provider_slug: String,
    /// Current status.
    pub status: AgentRunStatus,
    /// Whether a person may answer while the agent works.
    pub takes_answers: bool,
    /// Start timestamp (unix ms).
    pub started_at_unix_ms: u64,
    /// End timestamp (unix ms), when it ended.
    pub finished_at_unix_ms: Option<u64>,
}
