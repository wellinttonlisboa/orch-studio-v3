//! [`GetStageAgentsHandler`].

use orch_domain::{CardStage, ProjectId, StageAgentChoice};

use super::output::GetStageAgentsOutput;
use super::query::GetStageAgentsQuery;
use crate::agent_profile::StageAgentReader;
use crate::shared::ports::PortError;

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
