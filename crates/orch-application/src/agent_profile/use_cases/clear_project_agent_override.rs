//! [`ClearProjectAgentOverrideHandler`].

use crate::agent_profile::ports::{AgentProfileRepository, ProjectAgentOverrideStore};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{
    AgentProfileSlug, EffectiveAgentProfile, ProjectId, resolve_effective_agent_profile,
};

/// `ClearProjectAgentOverrideQuery`.
pub struct ClearProjectAgentOverrideQuery {
    /// `project_id` field.
    pub project_id: String,
    /// Profile slug.
    pub slug: String,
}

/// `ClearProjectAgentOverrideOutput`.
pub struct ClearProjectAgentOverrideOutput {
    /// `item` field.
    pub item: EffectiveAgentProfile,
}

/// `ClearProjectAgentOverrideHandler`.
pub struct ClearProjectAgentOverrideHandler<'a> {
    projects: &'a dyn ProjectRepository,
    profiles: &'a dyn AgentProfileRepository,
    overrides: &'a dyn ProjectAgentOverrideStore,
}

impl<'a> ClearProjectAgentOverrideHandler<'a> {
    /// Returns `new`.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        profiles: &'a dyn AgentProfileRepository,
        overrides: &'a dyn ProjectAgentOverrideStore,
    ) -> Self {
        Self { projects, profiles, overrides }
    }

    /// Executes the use case.
    pub async fn handle(
        &self,
        query: ClearProjectAgentOverrideQuery,
    ) -> Result<ClearProjectAgentOverrideOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::NotFound("project not found".into()));
        }
        let slug =
            AgentProfileSlug::new(query.slug).map_err(|e| PortError::Validation(e.to_string()))?;
        let global = self
            .profiles
            .find_by_slug(&slug)
            .await?
            .ok_or_else(|| PortError::NotFound("agent profile not found".into()))?;
        self.overrides.clear_override(&project_id, &slug).await?;
        let item = resolve_effective_agent_profile(&global, None);
        Ok(ClearProjectAgentOverrideOutput { item })
    }
}
