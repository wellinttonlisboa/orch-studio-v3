//! Execute session rewind.

use crate::agent_session::ports::{
    AgentSessionRepository, SessionCheckpointRepository, SessionGitSnapshot,
};
use crate::shared::ports::{Clock, PortError};
use orch_domain::{AgentSession, AgentSessionId, RewindMode, SessionCheckpointId};

/// Executes rewind to checkpoint.
pub struct ExecuteSessionRewindQuery {
    /// Session id.
    pub session_id: String,
    /// Checkpoint id.
    pub checkpoint_id: String,
    /// Rewind mode token.
    pub mode: String,
}

/// Updated session after rewind.
pub struct ExecuteSessionRewindOutput {
    /// Session aggregate.
    pub session: AgentSession,
}

/// Handler.
pub struct ExecuteSessionRewindHandler<'a> {
    sessions: &'a dyn AgentSessionRepository,
    checkpoints: &'a dyn SessionCheckpointRepository,
    git_snapshot: &'a dyn SessionGitSnapshot,
    clock: &'a dyn Clock,
}

impl<'a> ExecuteSessionRewindHandler<'a> {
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

    /// Applies rewind.
    pub async fn handle(
        &self,
        query: ExecuteSessionRewindQuery,
    ) -> Result<ExecuteSessionRewindOutput, PortError> {
        let mode = RewindMode::from_str_token(&query.mode)
            .ok_or_else(|| PortError::Validation("invalid rewind mode".into()))?;
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let checkpoint_id = SessionCheckpointId::new(query.checkpoint_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let mut session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".into()))?;
        let checkpoint = self
            .checkpoints
            .get(&session_id, &checkpoint_id)
            .await?
            .ok_or_else(|| PortError::Validation("checkpoint not found".into()))?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Repository("clock millis out of range".into()))?;
        session.truncate_messages(checkpoint.turn_index as usize, now);
        if matches!(mode, RewindMode::ConversationAndFiles)
            && let Some(ref sha) = checkpoint.git_tree_sha
        {
            self.git_snapshot.restore_tree(session.project_id(), sha).await?;
        }
        self.sessions.save(&session).await?;
        Ok(ExecuteSessionRewindOutput { session })
    }
}
