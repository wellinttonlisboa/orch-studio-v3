//! [`SendAgentSessionMessageHandler`].

use super::output::SendAgentSessionMessageOutput;
use super::query::SendAgentSessionMessageQuery;
use crate::agent_session::ports::{AgentSessionRepository, AgentSessionTurnRunner};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{
    AgentSessionId, AgentSessionMessage, AgentSessionMessageRole, AgentSessionStatus, ProjectId,
};

/// Appends a user turn and runs the configured provider.
pub struct SendAgentSessionMessageHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    runner: &'a dyn AgentSessionTurnRunner,
    clock: &'a dyn Clock,
}

impl<'a> SendAgentSessionMessageHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        runner: &'a dyn AgentSessionTurnRunner,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, sessions, runner, clock }
    }

    /// Runs one conversational turn and persists messages.
    pub async fn handle(
        &self,
        query: SendAgentSessionMessageQuery,
    ) -> Result<SendAgentSessionMessageOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let mut session = self
            .sessions
            .get(&project_id, &session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".to_owned()))?;
        if session.status() == AgentSessionStatus::Running {
            return Err(PortError::Validation("session is already running".to_owned()));
        }
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        let user_message =
            AgentSessionMessage::new(AgentSessionMessageRole::User, query.content.clone(), now)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        session.messages_mut().push(user_message);
        session.mark_running(now).map_err(|e| PortError::Validation(e.to_string()))?;
        self.sessions.save(&session).await?;

        let assistant_text = match self
            .runner
            .run_turn(&session_id, project.path(), session.provider_slug(), &query.content)
            .await
        {
            Ok(text) => text,
            Err(err) => {
                let fail_now = i64::try_from(self.clock.unix_millis())
                    .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
                session.mark_failed(fail_now);
                self.sessions.save(&session).await?;
                return Err(err);
            }
        };

        let done = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        let assistant_message =
            AgentSessionMessage::new(AgentSessionMessageRole::Assistant, assistant_text, done)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        session.messages_mut().push(assistant_message);
        session.mark_idle(done);
        self.sessions.save(&session).await?;
        Ok(SendAgentSessionMessageOutput { session })
    }
}
