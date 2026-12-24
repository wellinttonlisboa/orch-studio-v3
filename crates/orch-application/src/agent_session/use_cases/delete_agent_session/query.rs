//! [`DeleteAgentSessionQuery`].

/// Deletes one agent session for a project.
pub struct DeleteAgentSessionQuery {
    /// Registered project id.
    pub project_id: String,
    /// Session id to delete.
    pub session_id: String,
}
