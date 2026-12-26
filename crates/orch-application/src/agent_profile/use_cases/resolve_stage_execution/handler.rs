//! [`ResolveStageExecutionHandler`].

use orch_domain::{
    AgentExecutionSettings, AgentKindSlug, EffectiveAgentProfile, PermissionCeiling,
    select_stage_profile,
};

use super::query::ResolveStageExecutionQuery;
use crate::agent_profile::ports::{
    AgentProfileRepository, ProjectAgentOverrideStore, ProviderModelCatalogPort,
};
use crate::agent_profile::use_cases::list_project_agent_profiles::{
    ListProjectAgentProfilesHandler, ListProjectAgentProfilesQuery,
};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Turns the project's agent profiles into the settings of one execution.
pub struct ResolveStageExecutionHandler<'a> {
    projects: &'a dyn ProjectRepository,
    profiles: &'a dyn AgentProfileRepository,
    overrides: &'a dyn ProjectAgentOverrideStore,
    catalogs: &'a dyn ProviderModelCatalogPort,
}

impl<'a> ResolveStageExecutionHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        profiles: &'a dyn AgentProfileRepository,
        overrides: &'a dyn ProjectAgentOverrideStore,
        catalogs: &'a dyn ProviderModelCatalogPort,
    ) -> Self {
        Self { projects, profiles, overrides, catalogs }
    }

    /// Returns read-only settings when no profile covers the stage.
    pub async fn handle(
        &self,
        query: ResolveStageExecutionQuery,
    ) -> Result<AgentExecutionSettings, PortError> {
        let provider = AgentKindSlug::new(query.provider_slug)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let effective =
            ListProjectAgentProfilesHandler::new(self.projects, self.profiles, self.overrides)
                .handle(ListProjectAgentProfilesQuery { project_id: query.project_id })
                .await?
                .items;
        let profiles = effective.iter().map(EffectiveAgentProfile::profile);
        let Some(profile) = select_stage_profile(profiles, query.stage, &provider) else {
            return Ok(AgentExecutionSettings::without_profile(PermissionCeiling::ReadOnly));
        };
        let catalogs = self.catalogs.list_catalogs().await?;
        let catalog = catalogs.iter().find(|catalog| catalog.provider_id() == &provider);
        Ok(AgentExecutionSettings::for_profile(profile, catalog))
    }
}
