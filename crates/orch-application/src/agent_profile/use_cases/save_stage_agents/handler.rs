//! [`SaveStageAgentsHandler`].

use std::collections::BTreeMap;

use orch_domain::{CardStage, ProjectId, StageAgents};

use super::query::SaveStageAgentsQuery;
use crate::agent_profile::StageAgentReader;
use crate::agent_profile::parse_stage_agent_choice::{parse_provider, parse_stage_agent_choice};
use crate::shared::ports::PortError;

/// Code of a pick refused because its profile does not exist.
const PROFILE_NOT_FOUND: &str = "agent.profile_not_found";

/// Keeps who works on each stage.
pub struct SaveStageAgentsHandler<'a> {
    reader: StageAgentReader<'a>,
}

impl<'a> SaveStageAgentsHandler<'a> {
    /// Creates the handler.
    pub const fn new(reader: StageAgentReader<'a>) -> Self {
        Self { reader }
    }

    /// Executes the use case.
    pub async fn handle(&self, query: SaveStageAgentsQuery) -> Result<(), PortError> {
        let project_id = query.project_id.map(ProjectId::new).transpose();
        let project_id = project_id.map_err(|e| PortError::Validation(e.to_string()))?;
        let known = self.reader.read(project_id.as_ref()).await?.profiles;
        let mut choices = BTreeMap::new();
        for input in query.stages {
            let stage = CardStage::from_work_token(&input.stage)
                .ok_or_else(|| PortError::Validation(format!("invalid stage: {}", input.stage)))?;
            let choice = parse_stage_agent_choice(input.profile_slug, input.provider_slug)?;
            if let Some(slug) = &choice.profile
                && !known.iter().any(|effective| effective.profile().slug() == slug)
            {
                let subject = slug.as_str().to_owned();
                return Err(PortError::Refused { code: PROFILE_NOT_FOUND, subject });
            }
            choices.insert(stage, choice);
        }
        let agents = StageAgents::new(parse_provider(query.default_provider)?, choices);
        self.reader.stage_agents.save(project_id.as_ref(), &agents).await
    }
}
