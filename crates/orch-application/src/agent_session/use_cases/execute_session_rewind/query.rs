//! Execute rewind command.

/// Executes rewind to checkpoint.
pub struct ExecuteSessionRewindQuery {
    /// Session id.
    pub session_id: String,
    /// Checkpoint id.
    pub checkpoint_id: String,
    /// Rewind mode token.
    pub mode: String,
}
