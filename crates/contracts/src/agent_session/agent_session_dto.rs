//! Persisted agent session on the wire.

use application::agent_session::AgentSessionStanding;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::agent_session_message_dto::AgentSessionMessageDto;
use super::queued_message_dto::QueuedMessageDto;
use crate::agent_run::AgentRunSnapshotDto;

/// Agent session document exposed over HTTP / IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentSessionDto {
    /// Session id.
    pub id: String,
    /// Owning project id.
    pub project_id: String,
    /// Display title.
    pub title: String,
    /// Configured provider slug.
    pub provider_slug: String,
    /// `read_only`, `workspace_write`, or `approval_required`.
    pub permission_ceiling: String,
    /// Branch of its own copy of the project, when it has one.
    pub copy_branch: Option<String>,
    /// Whether the agent can sum up what it remembers of it.
    pub can_sum_up: bool,
    /// Lifecycle status token.
    pub status: String,
    /// Conversation transcript.
    pub messages: Vec<AgentSessionMessageDto>,
    /// The agent that is answering now.
    pub run: Option<AgentRunSnapshotDto>,
    /// Messages that wait for it, the next first.
    pub queue: Vec<QueuedMessageDto>,
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
    /// Last updated at (Unix ms).
    pub updated_at_unix_ms: i64,
}

impl From<AgentSessionStanding> for AgentSessionDto {
    fn from(standing: AgentSessionStanding) -> Self {
        let AgentSessionStanding { session: value, run, queue } = standing;
        Self {
            id: value.id().as_str().to_owned(),
            project_id: value.project_id().as_str().to_owned(),
            title: value.title().to_owned(),
            provider_slug: value.provider_slug().to_owned(),
            permission_ceiling: value.permission_ceiling().as_str().to_owned(),
            copy_branch: value.copy().map(|copy| copy.branch.clone()),
            can_sum_up: value.sum_up().is_some(),
            run: run.map(Into::into),
            queue: queue.into_iter().map(Into::into).collect(),
            status: value.status().as_str().to_owned(),
            messages: value.messages().iter().cloned().map(Into::into).collect(),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}
