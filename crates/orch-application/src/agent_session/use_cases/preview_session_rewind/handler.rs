//! Preview session rewind.

use orch_domain::{AgentSessionId, RewindPreview, SessionCheckpointId};

use super::output::PreviewSessionRewindOutput;
use super::query::PreviewSessionRewindQuery;
use crate::agent_session::ports::{
    AgentSessionRepository, SessionCheckpointRepository, SessionGitSnapshot,
};
use crate::shared::ports::PortError;

/// Handler.
pub struct PreviewSessionRewindHandler<'a> {
    sessions: &'a dyn AgentSessionRepository,
    checkpoints: &'a dyn SessionCheckpointRepository,
    git_snapshot: &'a dyn SessionGitSnapshot,
}

impl<'a> PreviewSessionRewindHandler<'a> {
    /// Constructs dependencies.
    #[must_use]
    pub const fn new(
        sessions: &'a dyn AgentSessionRepository,
        checkpoints: &'a dyn SessionCheckpointRepository,
        git_snapshot: &'a dyn SessionGitSnapshot,
    ) -> Self {
        Self { sessions, checkpoints, git_snapshot }
    }

    /// Builds preview.
    pub async fn handle(
        &self,
        query: PreviewSessionRewindQuery,
    ) -> Result<PreviewSessionRewindOutput, PortError> {
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let checkpoint_id = SessionCheckpointId::new(query.checkpoint_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".into()))?;
        let checkpoint = self
            .checkpoints
            .get(&session_id, &checkpoint_id)
            .await?
            .ok_or_else(|| PortError::Validation("checkpoint not found".into()))?;
        let keep = checkpoint.turn_index as usize;
        let messages_to_remove = session.messages()[keep..].to_vec();
        let file_changes = if let Some(ref sha) = checkpoint.git_tree_sha {
            self.git_snapshot.preview_restore(session.project_id(), sha).await?
        } else {
            Vec::new()
        };
        Ok(PreviewSessionRewindOutput {
            preview: RewindPreview { messages_to_remove, file_changes },
        })
    }
}
