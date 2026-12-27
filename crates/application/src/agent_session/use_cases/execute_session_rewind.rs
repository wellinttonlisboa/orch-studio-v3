//! Execute session rewind.

use crate::agent_run::ports::AgentRunRegistry;
use crate::agent_session::ports::{
    AgentSessionRepository, SessionCheckpointRepository, SessionGitSnapshot,
};
use crate::agent_session::project_of_session::project_path_of;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use domain::{AgentRunOwner, AgentSession, AgentSessionId, RewindMode, SessionCheckpointId};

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
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    checkpoints: &'a dyn SessionCheckpointRepository,
    git_snapshot: &'a dyn SessionGitSnapshot,
    runs: &'a dyn AgentRunRegistry,
    clock: &'a dyn Clock,
}

impl<'a> ExecuteSessionRewindHandler<'a> {
    /// Constructs dependencies.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        checkpoints: &'a dyn SessionCheckpointRepository,
        git_snapshot: &'a dyn SessionGitSnapshot,
        runs: &'a dyn AgentRunRegistry,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, sessions, checkpoints, git_snapshot, runs, clock }
    }

    /// Applies rewind. It is refused while the agent works.
    pub async fn handle(
        &self,
        query: ExecuteSessionRewindQuery,
    ) -> Result<ExecuteSessionRewindOutput, PortError> {
        let mode = RewindMode::from_str_token(&query.mode)
            .ok_or_else(|| PortError::invalid("request.invalid_value", ""))?;
        let session_id = AgentSessionId::new(query.session_id).map_err(PortError::rejected)?;
        let checkpoint_id =
            SessionCheckpointId::new(query.checkpoint_id).map_err(PortError::rejected)?;
        let mut session = self
            .sessions
            .find_by_id(&session_id)
            .await?
            .ok_or_else(|| PortError::missing("session.not_found", ""))?;
        let project = project_path_of(self.projects, &session).await?;
        let folder = session.working_folder(&project);
        // The agent would go on in a project that changed under it.
        let owner = AgentRunOwner::Conversation(session_id.clone());
        if self.runs.active(session.project_id(), &owner).await?.is_some() {
            return Err(PortError::Refused { code: "session.busy", subject: String::new() });
        }
        let checkpoint = self
            .checkpoints
            .get(&session_id, &checkpoint_id)
            .await?
            .ok_or_else(|| PortError::missing("session.checkpoint_not_found", ""))?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Repository("clock millis out of range".into()))?;
        session.truncate_messages(checkpoint.turn_index as usize, now);
        if matches!(mode, RewindMode::ConversationAndFiles)
            && let Some(ref sha) = checkpoint.git_tree_sha
        {
            self.git_snapshot.restore_tree(&folder, sha).await?;
        }
        self.sessions.save(&session).await?;
        Ok(ExecuteSessionRewindOutput { session })
    }
}
