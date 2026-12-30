//! [`CreateAgentSessionHandler`].

use crate::agent_session::ports::{AgentSessionRepository, SessionCopies};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use crate::shared::unique_entity_id::unique_entity_id;
use domain::{
    AgentSession, AgentSessionCreateParams, AgentSessionId, PermissionCeiling, ProjectId,
};

/// Creates a new empty agent session.
pub struct CreateAgentSessionQuery {
    /// Registered project id.
    pub project_id: String,
    /// Display title for the session.
    pub title: String,
    /// Configured agent provider slug.
    pub provider_slug: String,
    /// What the agent may do without asking; it asks for everything when none is given.
    pub permission_ceiling: Option<String>,
    /// Model to request; none leaves the choice to the provider.
    pub model_id: Option<String>,
    /// Reasoning depth to request; none leaves the choice to the provider.
    pub reasoning_effort: Option<String>,
    /// Whether it works in a copy of the project instead of in its folder.
    pub separate_copy: bool,
}

/// Created session aggregate.
pub struct CreateAgentSessionOutput {
    /// Persisted session.
    pub session: AgentSession,
}

/// Creates a new agent session document.
pub struct CreateAgentSessionHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    copies: &'a dyn SessionCopies,
    clock: &'a dyn Clock,
}

impl<'a> CreateAgentSessionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        copies: &'a dyn SessionCopies,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, sessions, copies, clock }
    }

    /// Persists a new session document for the project.
    pub async fn handle(
        &self,
        query: CreateAgentSessionQuery,
    ) -> Result<CreateAgentSessionOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let permission_ceiling =
            query.permission_ceiling.map_or(Ok(PermissionCeiling::ApprovalRequired), |own| {
                PermissionCeiling::from_str_token(&own).map_err(PortError::rejected)
            })?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        let id =
            AgentSessionId::new(unique_entity_id("session", now)).map_err(PortError::rejected)?;
        let mut session = AgentSession::create(AgentSessionCreateParams {
            id,
            project_id,
            title: query.title,
            provider_slug: query.provider_slug,
            permission_ceiling,
            model_id: query.model_id.filter(|own| !own.trim().is_empty()),
            reasoning_effort: query.reasoning_effort.filter(|own| !own.trim().is_empty()),
            created_at_unix_ms: now,
        })
        .map_err(PortError::rejected)?;
        if query.separate_copy {
            let copy = self.copies.create(project.path(), session.id(), session.title()).await?;
            session.work_in(Some(copy));
        }
        self.sessions.save(&session).await?;
        Ok(CreateAgentSessionOutput { session })
    }
}
