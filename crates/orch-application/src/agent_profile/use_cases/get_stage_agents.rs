//! [`GetStageAgentsHandler`].

use crate::agent_profile::StageAgentReader;
use crate::shared::ports::PortError;
use orch_domain::{
    CardStage, ProjectId, StageAgent, StageAgentChoice, StageAgentError, StageAgents,
};

/// Asks for the agents of a project or, without one, of every project.
#[derive(Debug, Clone)]
pub struct GetStageAgentsQuery {
    /// Project id.
    pub project_id: Option<String>,
}

/// What was picked in the scope and the agent each stage ends up with.
#[derive(Debug, Clone)]
pub struct GetStageAgentsOutput {
    /// Picks of the scope.
    pub picked: StageAgents,
    /// Agent of every stage with work to do, in order.
    pub agents: Vec<(CardStage, Result<StageAgent, StageAgentError>)>,
}

/// Shows the agent of each stage and who decided it.
pub struct GetStageAgentsHandler<'a> {
    reader: StageAgentReader<'a>,
}

impl<'a> GetStageAgentsHandler<'a> {
    /// Creates the handler.
    pub const fn new(reader: StageAgentReader<'a>) -> Self {
        Self { reader }
    }

    /// Executes the use case.
    pub async fn handle(
        &self,
        query: GetStageAgentsQuery,
    ) -> Result<GetStageAgentsOutput, PortError> {
        let project_id = query.project_id.map(ProjectId::new).transpose();
        let project_id = project_id.map_err(|e| PortError::Validation(e.to_string()))?;
        let read = self.reader.read(project_id.as_ref()).await?;
        let once = StageAgentChoice::default();
        let agents =
            CardStage::WORK.map(|stage| (stage, read.agent_of(stage, &once))).into_iter().collect();
        let picked = if project_id.is_some() { read.project } else { read.global };
        Ok(GetStageAgentsOutput { picked, agents })
    }
}
