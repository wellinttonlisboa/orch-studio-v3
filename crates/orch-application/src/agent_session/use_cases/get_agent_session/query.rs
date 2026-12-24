//! [`GetAgentSessionQuery`].

/// Loads one agent session.
pub struct GetAgentSessionQuery {
    /// Registered project id.
    pub project_id: String,
    /// Session id.
    pub session_id: String,
}
