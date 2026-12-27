//! [`AgentRunSnapshot`] — a run and where it stands.

use super::agent_run_id::AgentRunId;
use super::agent_run_owner::AgentRunOwner;
use super::agent_run_snapshot_params::AgentRunSnapshotParams;
use super::agent_run_status::AgentRunStatus;
use crate::board::{CardId, CardStage};

/// Point-in-time agent run state for UI and APIs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRunSnapshot {
    id: AgentRunId,
    owner: AgentRunOwner,
    stage: Option<CardStage>,
    provider_slug: String,
    status: AgentRunStatus,
    takes_answers: bool,
    waits_for_person: bool,
    started_at_unix_ms: u64,
    finished_at_unix_ms: Option<u64>,
}

impl AgentRunSnapshot {
    /// Creates a snapshot from structured parameters.
    #[must_use]
    pub fn from_params(params: AgentRunSnapshotParams) -> Self {
        Self {
            id: params.id,
            owner: params.owner,
            stage: params.stage,
            provider_slug: params.provider_slug,
            status: params.status,
            takes_answers: params.takes_answers,
            waits_for_person: false,
            started_at_unix_ms: params.started_at_unix_ms,
            finished_at_unix_ms: params.finished_at_unix_ms,
        }
    }

    /// Run id.
    #[must_use]
    pub fn id(&self) -> &AgentRunId {
        &self.id
    }

    /// What the agent works for.
    #[must_use]
    pub const fn owner(&self) -> &AgentRunOwner {
        &self.owner
    }

    /// The card, when it works for one.
    #[must_use]
    pub const fn card_id(&self) -> Option<&CardId> {
        match &self.owner {
            AgentRunOwner::Card(id) => Some(id),
            AgentRunOwner::Conversation(_) => None,
        }
    }

    /// Stage of the card, when it works for one.
    #[must_use]
    pub const fn stage(&self) -> Option<CardStage> {
        self.stage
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

    /// Whether a person may answer while the agent works. Some CLIs refuse instead of asking,
    /// and nobody answers a run that ended.
    #[must_use]
    pub const fn takes_answers(&self) -> bool {
        self.takes_answers
    }

    /// Whether the agent stands still until a person answers.
    #[must_use]
    pub const fn waits_for_person(&self) -> bool {
        self.waits_for_person
    }

    /// The agent begins or stops to wait for a person. One that was told to stop waits for nobody.
    pub const fn wait_for_person(&mut self, waits: bool) {
        self.waits_for_person = waits && matches!(self.status, AgentRunStatus::Running);
    }

    /// Start timestamp (unix ms).
    #[must_use]
    pub const fn started_at_unix_ms(&self) -> u64 {
        self.started_at_unix_ms
    }

    /// End timestamp (unix ms), when it ended.
    #[must_use]
    pub const fn finished_at_unix_ms(&self) -> Option<u64> {
        self.finished_at_unix_ms
    }

    /// Ends the run.
    pub const fn end(&mut self, status: AgentRunStatus, now: u64) {
        self.status = status;
        self.takes_answers = false;
        self.waits_for_person = false;
        self.finished_at_unix_ms = Some(now);
    }
}
