//! [`SendAgentSessionMessageQuery`].

/// User message submitted to an agent session.
pub struct SendAgentSessionMessageQuery {
    /// Registered project id.
    pub project_id: String,
    /// Target session id.
    pub session_id: String,
    /// User prompt text.
    pub content: String,
}
