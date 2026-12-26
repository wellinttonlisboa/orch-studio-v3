//! [`ResolveStageExecutionHandler`].

use orch_domain::{
    AgentExecutionSettings, AgentKindSlug, EffectiveAgentProfile, PermissionCeiling, ProjectId,
    select_stage_profile,
};

use super::output::StageExecution;
use super::query::ResolveStageExecutionQuery;
use crate::agent_profile::ports::{
    AgentProfileRepository, ProjectAgentOverrideStore, ProviderModelCatalogPort,
};
use crate::agent_profile::use_cases::list_project_agent_profiles::{
    ListProjectAgentProfilesHandler, ListProjectAgentProfilesQuery,
};
use crate::mcp::use_cases::{ConnectMcpServersHandler, ConnectMcpServersQuery};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Turns the project's agent profiles into the settings of one execution.
pub struct ResolveStageExecutionHandler<'a> {
    projects: &'a dyn ProjectRepository,
    profiles: &'a dyn AgentProfileRepository,
    overrides: &'a dyn ProjectAgentOverrideStore,
    catalogs: &'a dyn ProviderModelCatalogPort,
    mcp: ConnectMcpServersHandler<'a>,
}

impl<'a> ResolveStageExecutionHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        profiles: &'a dyn AgentProfileRepository,
        overrides: &'a dyn ProjectAgentOverrideStore,
        catalogs: &'a dyn ProviderModelCatalogPort,
        mcp: ConnectMcpServersHandler<'a>,
    ) -> Self {
        Self { projects, profiles, overrides, catalogs, mcp }
    }

    /// A stage without a profile runs read-only, with every enabled MCP server.
    pub async fn handle(
        &self,
        query: ResolveStageExecutionQuery,
    ) -> Result<StageExecution, PortError> {
        let provider = AgentKindSlug::new(query.provider_slug.clone())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let project_id = ProjectId::new(query.project_id.clone())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let effective =
            ListProjectAgentProfilesHandler::new(self.projects, self.profiles, self.overrides)
                .handle(ListProjectAgentProfilesQuery { project_id: query.project_id })
                .await?
                .items;
        let profiles = effective.iter().map(EffectiveAgentProfile::profile);
        let profile = select_stage_profile(profiles, query.stage, &provider);
        let settings = match profile {
            Some(profile) => {
                let catalogs = self.catalogs.list_catalogs().await?;
                let catalog = catalogs.iter().find(|catalog| catalog.provider_id() == &provider);
                AgentExecutionSettings::for_profile(profile, catalog)
            }
            None => AgentExecutionSettings::without_profile(PermissionCeiling::ReadOnly),
        };
        let mcp_servers = self
            .mcp
            .handle(ConnectMcpServersQuery {
                project_id,
                profile: profile.map(|profile| profile.slug().clone()),
                allowed: profile
                    .map(|profile| profile.allowed_mcp_servers().to_vec())
                    .unwrap_or_default(),
            })
            .await?;
        Ok(StageExecution { provider_slug: query.provider_slug, settings, mcp_servers })
    }
}
