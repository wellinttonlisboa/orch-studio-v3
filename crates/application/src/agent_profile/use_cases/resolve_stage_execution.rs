//! [`ResolveStageExecutionHandler`].

use crate::agent_profile::StageAgentReader;
use crate::agent_profile::parse_stage_agent_choice::parse_stage_agent_choice;
use crate::agent_profile::ports::ProviderModelCatalogPort;
use crate::mcp::use_cases::{ConnectMcpServersHandler, ConnectMcpServersQuery};
use crate::shared::ports::PortError;
use crate::skills::SkillReader;
use domain::{
    AgentExecutionSettings, AgentRunOwner, AgentTask, CardId, CardStage, ConnectedMcpServer,
    PermissionCeiling, ProjectId, StageAgentError,
};

/// Asks who runs a stage of a project and how.
#[derive(Debug, Clone)]
pub struct ResolveStageExecutionQuery {
    /// Project id.
    pub project_id: String,
    /// Card of the run.
    pub card_id: CardId,
    /// Stage to run.
    pub stage: CardStage,
    /// Agent for this run only.
    pub profile_slug: Option<String>,
    /// CLI for this run only.
    pub provider_slug: Option<String>,
}

/// Everything a stage run needs besides its prompt.
#[derive(Debug, Clone)]
pub struct StageExecution {
    /// Provider CLI that runs the stage.
    pub provider_slug: String,
    /// Model, effort, ceiling and instructions.
    pub settings: AgentExecutionSettings,
    /// MCP servers the agent may call.
    pub mcp_servers: Vec<ConnectedMcpServer>,
}

impl StageExecution {
    /// Completes the run with its prompt.
    pub fn into_task(self, prompt: String) -> AgentTask {
        AgentTask {
            images: Vec::new(),
            memory: domain::AgentMemory::None,
            provider_slug: self.provider_slug,
            prompt,
            settings: self.settings,
            mcp_servers: self.mcp_servers,
        }
    }
}

/// Code of a run refused because the agent of the stage was deleted.
const PROFILE_NOT_FOUND: &str = "agent.profile_not_found";
/// Code of a run refused because nobody works on the stage.
const NO_AGENT: &str = "agent.none_for_stage";

/// Turns the agent of a stage into the settings of one execution.
pub struct ResolveStageExecutionHandler<'a> {
    agents: StageAgentReader<'a>,
    catalogs: &'a dyn ProviderModelCatalogPort,
    mcp: ConnectMcpServersHandler<'a>,
    skills: SkillReader<'a>,
}

impl<'a> ResolveStageExecutionHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        agents: StageAgentReader<'a>,
        catalogs: &'a dyn ProviderModelCatalogPort,
        mcp: ConnectMcpServersHandler<'a>,
        skills: SkillReader<'a>,
    ) -> Self {
        Self { agents, catalogs, mcp, skills }
    }

    /// A stage without a profile runs read-only, with every enabled MCP server.
    pub async fn handle(
        &self,
        query: ResolveStageExecutionQuery,
    ) -> Result<StageExecution, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let once = parse_stage_agent_choice(query.profile_slug, query.provider_slug)?;
        let agents = self.agents.read(Some(&project_id)).await?;
        let agent = agents.agent_of(query.stage, &once).map_err(|error| match error {
            StageAgentError::ProfileNotFound(subject) => {
                PortError::Refused { code: PROFILE_NOT_FOUND, subject }
            }
            StageAgentError::NoAgent => {
                PortError::Refused { code: NO_AGENT, subject: String::new() }
            }
        })?;
        let profile = agent.profile.as_ref();
        let settings = match profile {
            Some(profile) => {
                let catalogs = self.catalogs.list_catalogs().await?;
                let catalog =
                    catalogs.iter().find(|catalog| catalog.provider_id() == &agent.provider);
                let skills = self.skills.picked(&project_id, profile.skill_ids()).await?;
                AgentExecutionSettings::for_profile(profile, catalog)
                    .with_skills(&skills)
                    .map_err(PortError::rejected)?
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
                owner: AgentRunOwner::Card(query.card_id),
            })
            .await?;
        let provider_slug = agent.provider.as_str().to_owned();
        Ok(StageExecution { provider_slug, settings, mcp_servers })
    }
}
