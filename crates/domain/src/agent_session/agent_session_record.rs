//! [`AgentSessionRecord`] persistence shape.

use super::agent_session_id::AgentSessionId;
use super::agent_session_message::AgentSessionMessage;
use super::agent_session_status::AgentSessionStatus;
use crate::project::ProjectId;

/// Rehydration payload for [`super::AgentSession`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSessionRecord {
    /// Session id.
    pub id: AgentSessionId,
    /// Owning project.
    pub project_id: ProjectId,
    /// Display title.
    pub title: String,
    /// Provider slug.
    pub provider_slug: String,
    /// Lifecycle status.
    pub status: AgentSessionStatus,
    /// Transcript rows.
    pub messages: Vec<AgentSessionMessage>,
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
    /// Updated at (Unix ms).
    pub updated_at_unix_ms: i64,
}
