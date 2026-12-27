//! [`AgentSessionCreateParams`] for new sessions.

use super::agent_session_id::AgentSessionId;
use crate::agent_profile::PermissionCeiling;
use crate::project::ProjectId;

/// Inputs for creating a new agent session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSessionCreateParams {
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
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
}
