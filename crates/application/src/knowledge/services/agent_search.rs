//! [`AgentSearch`].

use domain::{AgentRunOwner, ConnectedMcpServer, ProjectId};

use crate::knowledge::ports::{KnowledgeServer, MemoryChoicesRepository};
use crate::shared::ports::PortError;

/// Lets agents search what is known about a project while they work.
#[derive(Clone, Copy)]
pub struct AgentSearch<'a> {
    /// Whether the person wants agents to know it.
    pub choices: &'a dyn MemoryChoicesRepository,
    /// Where they search.
    pub server: &'a dyn KnowledgeServer,
}

impl AgentSearch<'_> {
    /// The server for an agent, or nothing where agents are not reminded of anything.
    pub async fn server_for(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
    ) -> Result<Option<ConnectedMcpServer>, PortError> {
        let own = self.choices.load(Some(project_id)).await?;
        let remembers = own.over(self.choices.load(None).await?).remembers();
        Ok(remembers.then(|| self.server.for_agent(project_id, owner)).flatten())
    }
}
