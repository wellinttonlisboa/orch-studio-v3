//! [`KnowledgeServer`].

use domain::{AgentRunOwner, ConnectedMcpServer, ProjectId};

/// The MCP server of this app, where agents search what is known about a project.
pub trait KnowledgeServer: Send + Sync {
    /// The one for who works for `owner`. None when this program cannot be started as a server.
    fn for_agent(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
    ) -> Option<ConnectedMcpServer>;
}
