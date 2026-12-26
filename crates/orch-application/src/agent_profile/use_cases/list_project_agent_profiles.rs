//! [`ListProjectAgentProfilesHandler`].

use crate::agent_profile::ports::{AgentProfileRepository, ProjectAgentOverrideStore};
use crate::agent_profile::use_cases::list_agent_profiles::{
    ListAgentProfilesHandler, ListAgentProfilesQuery,
};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{EffectiveAgentProfile, ProjectId, resolve_effective_agent_profile};

/// `ListProjectAgentProfilesQuery`.
pub struct ListProjectAgentProfilesQuery {
    /// `project_id` field.
    pub project_id: String,
}

/// `ListProjectAgentProfilesOutput`.
pub struct ListProjectAgentProfilesOutput {
    /// `items` field.
    pub items: Vec<EffectiveAgentProfile>,
}

/// `ListProjectAgentProfilesHandler`.
pub struct ListProjectAgentProfilesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    profiles: &'a dyn AgentProfileRepository,
    overrides: &'a dyn ProjectAgentOverrideStore,
}

impl<'a> ListProjectAgentProfilesHandler<'a> {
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
        query: ListProjectAgentProfilesQuery,
    ) -> Result<ListProjectAgentProfilesOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::NotFound("project not found".into()));
        }
        let globals = ListAgentProfilesHandler::new(self.profiles)
            .handle(ListAgentProfilesQuery)
            .await?
            .items;
        let mut items = Vec::with_capacity(globals.len());
        for global in globals {
            let override_doc = self.overrides.load_override(&project_id, global.slug()).await?;
            items.push(resolve_effective_agent_profile(&global, override_doc.as_ref()));
        }
        Ok(ListProjectAgentProfilesOutput { items })
    }
}
