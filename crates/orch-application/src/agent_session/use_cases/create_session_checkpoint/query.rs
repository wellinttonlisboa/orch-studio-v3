//! Create checkpoint command.

/// Creates a checkpoint for a session.
pub struct CreateSessionCheckpointQuery {
    /// Session id.
    pub session_id: String,
    /// Optional label.
    pub label: Option<String>,
}
