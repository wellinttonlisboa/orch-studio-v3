//! [`AgentSessionRecord`] persistence shape.

use super::agent_session_id::AgentSessionId;
use super::agent_session_message::AgentSessionMessage;
use super::agent_session_status::AgentSessionStatus;
use super::cli_session::CliSession;
use super::session_copy::SessionCopy;
use crate::agent_profile::PermissionCeiling;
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
    /// What the agent may do without asking.
    pub permission_ceiling: PermissionCeiling,
    /// Model to request; none leaves the choice to the provider.
    pub model_id: Option<String>,
    /// Reasoning depth to request; none leaves the choice to the provider.
    pub reasoning_effort: Option<String>,
    /// Its own copy of the project, when it has one.
    pub copy: Option<SessionCopy>,
    /// Lifecycle status.
    pub status: AgentSessionStatus,
    /// Transcript rows.
    pub messages: Vec<AgentSessionMessage>,
    /// What each CLI keeps of it.
    pub cli_sessions: Vec<CliSession>,
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
    /// Updated at (Unix ms).
    pub updated_at_unix_ms: i64,
}
