//! Parameters for constructing an [`AgentRunSnapshot`].

use super::agent_run_id::AgentRunId;
use super::agent_run_owner::AgentRunOwner;
use super::agent_run_status::AgentRunStatus;
use crate::board::CardStage;

/// Inputs required to build a new [`AgentRunSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRunSnapshotParams {
    /// Run identifier.
    pub id: AgentRunId,
    /// What the agent works for.
    pub owner: AgentRunOwner,
    /// Stage of the card, when it is for one.
    pub stage: Option<CardStage>,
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
