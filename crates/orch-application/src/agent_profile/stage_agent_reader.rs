//! [`StageAgentReader`].

use orch_domain::{EffectiveAgentProfile, EffectiveProfileSource, ProjectId, StageAgents};

use super::project_stage_agents::ProjectStageAgents;
use crate::agent_profile::ports::{
    AgentProfileRepository, ProjectAgentOverrideStore, StageAgentsRepository,
};
use crate::agent_profile::use_cases::{
    ListAgentProfilesHandler, ListAgentProfilesQuery, ListProjectAgentProfilesHandler,
    ListProjectAgentProfilesQuery,
};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Reads what decides the agent of each stage.
#[derive(Clone, Copy)]
pub struct StageAgentReader<'a> {
    /// Registered projects.
    pub projects: &'a dyn ProjectRepository,
    /// Profiles of every project.
    pub profiles: &'a dyn AgentProfileRepository,
    /// Changes a project makes to the profiles.
    pub overrides: &'a dyn ProjectAgentOverrideStore,
    /// Picks by stage.
    pub stage_agents: &'a dyn StageAgentsRepository,
}

impl StageAgentReader<'_> {
    /// Reads the picks and profiles of a project or, without one, of every project.
    pub async fn read(
        &self,
        project_id: Option<&ProjectId>,
    ) -> Result<ProjectStageAgents, PortError> {
        let global = self.stage_agents.load(None).await?;
        let Some(project_id) = project_id else {
            let profiles = ListAgentProfilesHandler::new(self.profiles)
                .handle(ListAgentProfilesQuery)
                .await?
                .items
                .iter()
                .map(|own| {
                    EffectiveAgentProfile::from_global(own, EffectiveProfileSource::Inherited)
                })
                .collect();
            return Ok(ProjectStageAgents { project: StageAgents::default(), global, profiles });
        };
        let profiles =
            ListProjectAgentProfilesHandler::new(self.projects, self.profiles, self.overrides)
                .handle(ListProjectAgentProfilesQuery {
                    project_id: project_id.as_str().to_owned(),
                })
                .await?
                .items;
        let project = self.stage_agents.load(Some(project_id)).await?;
        Ok(ProjectStageAgents { project, global, profiles })
    }
}
