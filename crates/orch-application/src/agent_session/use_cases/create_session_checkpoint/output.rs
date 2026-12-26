//! Create checkpoint output.

use orch_domain::SessionCheckpoint;

/// Created checkpoint.
pub struct CreateSessionCheckpointOutput {
    /// Checkpoint row.
    pub checkpoint: SessionCheckpoint,
}
