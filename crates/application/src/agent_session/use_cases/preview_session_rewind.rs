//! Preview session rewind.

use crate::agent_session::ports::{
    AgentSessionRepository, SessionCheckpointRepository, SessionGitSnapshot,
};
use crate::agent_session::project_of_session::project_path_of;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use domain::{AgentSessionId, AgentSessionMessage, RewindPreview, SessionCheckpointId};

/// Preview rewind impact.
pub struct PreviewSessionRewindQuery {
    /// Session id.
    pub session_id: String,
    /// Checkpoint id.
    pub checkpoint_id: String,
}

/// Dry-run rewind summary.
pub struct PreviewSessionRewindOutput {
    /// Preview payload.
    pub preview: RewindPreview,
}

/// Handler.
pub struct PreviewSessionRewindHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    checkpoints: &'a dyn SessionCheckpointRepository,
    git_snapshot: &'a dyn SessionGitSnapshot,
}

impl<'a> PreviewSessionRewindHandler<'a> {
    /// Constructs dependencies.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        checkpoints: &'a dyn SessionCheckpointRepository,
        git_snapshot: &'a dyn SessionGitSnapshot,
    ) -> Self {
        Self { projects, sessions, checkpoints, git_snapshot }
    }

    /// Builds preview.
    pub async fn handle(
        &self,
        query: PreviewSessionRewindQuery,
    ) -> Result<PreviewSessionRewindOutput, PortError> {
        let session_id = AgentSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let checkpoint_id =
            SessionCheckpointId::new(query.checkpoint_id).map_err(PortError::rejected)?;
        let session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::missing("session.not_found", ""))?;
        let project = project_path_of(self.projects, &session).await?;
        let folder = session.working_folder(&project);
        let checkpoint = self
            .checkpoints
            .get(&session_id, &checkpoint_id)
            .await?
            .ok_or_else(|| PortError::missing("session.checkpoint_not_found", ""))?;
        let messages_to_remove =
            messages_to_remove_after_checkpoint(session.messages(), checkpoint.turn_index);
        let file_changes = if let Some(ref sha) = checkpoint.git_tree_sha {
            self.git_snapshot.preview_restore(&folder, sha).await?
        } else {
            Vec::new()
        };
        Ok(PreviewSessionRewindOutput {
            preview: RewindPreview { messages_to_remove, file_changes },
        })
    }
}

fn messages_to_remove_after_checkpoint(
    messages: &[AgentSessionMessage],
    turn_index: u32,
) -> Vec<AgentSessionMessage> {
    let keep = (turn_index as usize).min(messages.len());
    messages[keep..].to_vec()
}

#[cfg(test)]
mod tests {
    use domain::{AgentSessionMessage, AgentSessionMessageRole};

    use super::messages_to_remove_after_checkpoint;

    fn message(content: &str) -> AgentSessionMessage {
        AgentSessionMessage::new(AgentSessionMessageRole::User, content, 0).expect("message")
    }

    #[test]
    fn does_not_panic_when_checkpoint_turn_exceeds_message_count() {
        let messages = vec![message("one"), message("two")];
        let removed = messages_to_remove_after_checkpoint(&messages, 5);
        assert_eq!(removed.len(), 0);
    }

    #[test]
    fn removes_suffix_from_turn_index() {
        let messages = vec![message("one"), message("two"), message("three")];
        let removed = messages_to_remove_after_checkpoint(&messages, 1);
        assert_eq!(removed.len(), 2);
        assert_eq!(removed[0].content(), "two");
    }
}
