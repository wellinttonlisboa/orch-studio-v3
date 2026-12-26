//! Session health query.

/// Computes session health for UI.
pub struct GetSessionHealthQuery {
    /// Session id.
    pub session_id: String,
    /// Whether stop is in progress.
    pub stopping: bool,
}
