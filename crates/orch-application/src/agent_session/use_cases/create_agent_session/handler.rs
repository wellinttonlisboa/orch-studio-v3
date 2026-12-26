//! [`CreateAgentSessionHandler`].

use super::output::CreateAgentSessionOutput;
use super::query::CreateAgentSessionQuery;
use crate::agent_session::ports::AgentSessionRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use crate::shared::unique_entity_id::unique_entity_id;
use orch_domain::{AgentSession, AgentSessionCreateParams, AgentSessionId, ProjectId};

/// Creates a new agent session document.
pub struct CreateAgentSessionHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    clock: &'a dyn Clock,
}

impl<'a> CreateAgentSessionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, sessions, clock }
    }

    /// Persists a new session document for the project.
    pub async fn handle(
        &self,
        query: CreateAgentSessionQuery,
    ) -> Result<CreateAgentSessionOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        let id = AgentSessionId::new(unique_entity_id("session", now))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let session = AgentSession::create(AgentSessionCreateParams {
            id,
            project_id,
            title: query.title,
            provider_slug: query.provider_slug,
            created_at_unix_ms: now,
        })
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.sessions.save(&session).await?;
        Ok(CreateAgentSessionOutput { session })
    }
}
