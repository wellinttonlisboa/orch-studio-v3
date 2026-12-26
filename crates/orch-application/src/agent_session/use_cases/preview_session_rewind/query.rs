//! Preview rewind query.

/// Preview rewind impact.
pub struct PreviewSessionRewindQuery {
    /// Session id.
    pub session_id: String,
    /// Checkpoint id.
    pub checkpoint_id: String,
}
