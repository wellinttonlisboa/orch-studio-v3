//! [`StopAgentSessionQuery`].

/// Stop signal for a running agent session.
pub struct StopAgentSessionQuery {
    /// Registered project id.
    pub project_id: String,
    /// Session id to stop.
    pub session_id: String,
}
