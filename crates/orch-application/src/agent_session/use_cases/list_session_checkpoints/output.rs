//! List checkpoints output.

use orch_domain::SessionCheckpoint;

/// Checkpoint rows.
pub struct ListSessionCheckpointsOutput {
    /// Checkpoints oldest-first.
    pub checkpoints: Vec<SessionCheckpoint>,
}
