//! [`SessionCheckpointRepository`] persistence port.

use async_trait::async_trait;
use domain::{AgentSessionId, SessionCheckpoint, SessionCheckpointId};

use crate::shared::ports::PortError;

/// Stores session checkpoints for rewind.
#[async_trait]
pub trait SessionCheckpointRepository: Send + Sync {
    /// Lists checkpoints for a session (oldest first).
    async fn list(&self, session_id: &AgentSessionId) -> Result<Vec<SessionCheckpoint>, PortError>;

    /// Persists a checkpoint.
    async fn save(&self, checkpoint: &SessionCheckpoint) -> Result<(), PortError>;

    /// Removes the checkpoints of a session, when the folder that they are of is gone.
    async fn forget(&self, session_id: &AgentSessionId) -> Result<(), PortError>;

    /// Loads one checkpoint.
    async fn get(
        &self,
        session_id: &AgentSessionId,
        checkpoint_id: &SessionCheckpointId,
    ) -> Result<Option<SessionCheckpoint>, PortError>;
}
