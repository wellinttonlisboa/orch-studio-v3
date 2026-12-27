//! [`SaveProjectAgentOverrideHandler`].

use crate::agent_profile::parse_project_agent_override::ProjectAgentOverrideInput;
use crate::agent_profile::ports::{AgentProfileRepository, ProjectAgentOverrideStore};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{EffectiveAgentProfile, ProjectId, resolve_effective_agent_profile};

/// `SaveProjectAgentOverrideQuery`.
pub struct SaveProjectAgentOverrideQuery {
    /// `project_id` field.
    pub project_id: String,
    /// Override field tokens.
    pub fields: ProjectAgentOverrideInput,
}

/// `SaveProjectAgentOverrideOutput`.
pub struct SaveProjectAgentOverrideOutput {
    /// `item` field.
    pub item: EffectiveAgentProfile,
}

/// `SaveProjectAgentOverrideHandler`.
pub struct SaveProjectAgentOverrideHandler<'a> {
    projects: &'a dyn ProjectRepository,
    profiles: &'a dyn AgentProfileRepository,
    overrides: &'a dyn ProjectAgentOverrideStore,
}

impl<'a> SaveProjectAgentOverrideHandler<'a> {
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
        query: SaveProjectAgentOverrideQuery,
    ) -> Result<SaveProjectAgentOverrideOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::missing("project.not_found", ""));
        }
        let override_doc = query.fields.to_override()?;
        let global = self
            .profiles
            .find_by_slug(override_doc.slug())
            .await?
            .ok_or_else(|| PortError::missing("agent_profile.not_found", ""))?;
        if !override_doc.has_overrides() {
            return Err(PortError::invalid("agent_profile.empty_override", ""));
        }
        self.overrides.save_override(&project_id, &override_doc).await?;
        let item = resolve_effective_agent_profile(&global, Some(&override_doc));
        Ok(SaveProjectAgentOverrideOutput { item })
    }
}
