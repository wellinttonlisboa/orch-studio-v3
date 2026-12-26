//! Creates a session checkpoint.

use crate::agent_session::ports::{
    AgentSessionRepository, SessionCheckpointRepository, SessionGitSnapshot,
};
use crate::shared::ports::{Clock, PortError};
use orch_domain::{AgentSessionId, SessionCheckpoint, SessionCheckpointId};

/// Creates a checkpoint for a session.
pub struct CreateSessionCheckpointQuery {
    /// Session id.
    pub session_id: String,
    /// Optional label.
    pub label: Option<String>,
}

/// Created checkpoint.
pub struct CreateSessionCheckpointOutput {
    /// Checkpoint row.
    pub checkpoint: SessionCheckpoint,
}

/// Handler.
pub struct CreateSessionCheckpointHandler<'a> {
    sessions: &'a dyn AgentSessionRepository,
    checkpoints: &'a dyn SessionCheckpointRepository,
    git_snapshot: &'a dyn SessionGitSnapshot,
    clock: &'a dyn Clock,
}

impl<'a> CreateSessionCheckpointHandler<'a> {
    /// Constructs dependencies.
    #[must_use]
    pub const fn new(
        sessions: &'a dyn AgentSessionRepository,
        checkpoints: &'a dyn SessionCheckpointRepository,
        git_snapshot: &'a dyn SessionGitSnapshot,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { sessions, checkpoints, git_snapshot, clock }
    }

    /// Creates checkpoint.
    pub async fn handle(
        &self,
        query: CreateSessionCheckpointQuery,
    ) -> Result<CreateSessionCheckpointOutput, PortError> {
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".into()))?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Repository("clock millis out of range".into()))?;
        let turn_index = session.messages().len() as u32;
        let git_tree_sha = self.git_snapshot.capture_tree(session.project_id()).await?;
        let label = query
            .label
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("Checkpoint at turn {turn_index}"));
        let id = SessionCheckpointId::new(format!("chk-{now}-{turn_index}"))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let checkpoint = SessionCheckpoint {
            id,
            session_id: session_id.clone(),
            turn_index,
            label,
            git_tree_sha,
            changed_files: Vec::new(),
            created_at_unix_ms: now,
        };
        self.checkpoints.save(&checkpoint).await?;
        Ok(CreateSessionCheckpointOutput { checkpoint })
    }
}
