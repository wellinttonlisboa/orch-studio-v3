//! Lists session checkpoints.

use crate::agent_session::ports::{AgentSessionRepository, SessionCheckpointRepository};
use crate::shared::ports::PortError;
use orch_domain::{AgentSessionId, SessionCheckpoint};

/// Lists checkpoints for a session.
pub struct ListSessionCheckpointsQuery {
    /// Session id string.
    pub session_id: String,
}

/// Checkpoint rows.
pub struct ListSessionCheckpointsOutput {
    /// Checkpoints oldest-first.
    pub checkpoints: Vec<SessionCheckpoint>,
}

/// Handler.
pub struct ListSessionCheckpointsHandler<'a> {
    sessions: &'a dyn AgentSessionRepository,
    checkpoints: &'a dyn SessionCheckpointRepository,
}

impl<'a> ListSessionCheckpointsHandler<'a> {
    /// Constructs dependencies.
    #[must_use]
    pub const fn new(
        sessions: &'a dyn AgentSessionRepository,
        checkpoints: &'a dyn SessionCheckpointRepository,
    ) -> Self {
        Self { sessions, checkpoints }
    }

    /// Runs list.
    pub async fn handle(
        &self,
        query: ListSessionCheckpointsQuery,
    ) -> Result<ListSessionCheckpointsOutput, PortError> {
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let _session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".into()))?;
        let checkpoints = self.checkpoints.list(&session_id).await?;
        Ok(ListSessionCheckpointsOutput { checkpoints })
    }
}
