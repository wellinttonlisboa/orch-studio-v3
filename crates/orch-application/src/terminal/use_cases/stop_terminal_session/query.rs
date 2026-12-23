//! Query input.

/// Stops a PTY session.
pub struct StopTerminalSessionQuery {
    pub session_id: String,
}
