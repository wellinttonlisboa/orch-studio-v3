//! [`ConnectMcpServersHandler`].

use crate::knowledge::services::AgentSearch;
use crate::mcp::ports::{McpCheckRepository, McpServerRepository};
use crate::mcp::services::{McpSecretReader, McpTransportResolver};
use crate::shared::ports::PortError;
use domain::{
    AgentProfileSlug, AgentRunOwner, ConnectedMcpServer, McpServerConfig, McpServerScope,
    ProjectId, select_mcp_servers,
};

/// Asks for the servers of one agent run.
#[derive(Debug, Clone)]
pub struct ConnectMcpServersQuery {
    /// Project the agent works in.
    pub project_id: ProjectId,
    /// Profile that runs; `None` for free sessions.
    pub profile: Option<AgentProfileSlug>,
    /// Server ids chosen in the profile; empty means every enabled server.
    pub allowed: Vec<String>,
    /// What the agent works for.
    pub owner: AgentRunOwner,
}

/// Code of a run stopped because a chosen server lacks its credential.
const SECRET_UNAVAILABLE: &str = "mcp.secret_unavailable";

/// Code of a run stopped because a chosen server did not pass its last check here.
const NOT_READY: &str = "mcp.not_ready";

/// Gathers the servers an agent run connects to and puts their secrets in place.
pub struct ConnectMcpServersHandler<'a> {
    servers: &'a dyn McpServerRepository,
    checks: &'a dyn McpCheckRepository,
    resolver: McpTransportResolver<'a>,
    knowledge: Option<AgentSearch<'a>>,
}

impl<'a> ConnectMcpServersHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        servers: &'a dyn McpServerRepository,
        checks: &'a dyn McpCheckRepository,
        resolver: McpTransportResolver<'a>,
    ) -> Self {
        Self { servers, checks, resolver, knowledge: None }
    }

    /// Also gives the agents what is known about the project, whatever their profile chose.
    #[must_use]
    pub const fn with_knowledge(self, knowledge: AgentSearch<'a>) -> Self {
        Self { knowledge: Some(knowledge), ..self }
    }

    /// A server that is not ready stops the run when the profile chose it, and is left out when
    /// it only came along with every other enabled server. One without any allowed tool has
    /// nothing to give and is left out too.
    pub async fn handle(
        &self,
        query: ConnectMcpServersQuery,
    ) -> Result<Vec<ConnectedMcpServer>, PortError> {
        let global = self.servers.list(&McpServerScope::Global).await?;
        let project = self.servers.list(&McpServerScope::Project(query.project_id.clone())).await?;
        let reader = McpSecretReader::Agent(query.profile.as_ref());
        let mut connected = Vec::new();
        for server in select_mcp_servers(global, project, &query.allowed) {
            match self.connect(&server, reader).await {
                Ok(Some(ready)) => connected.push(ready),
                Err(PortError::Refused { .. }) if query.allowed.is_empty() => {}
                Err(error) => return Err(error),
                Ok(None) => {}
            }
        }
        if let Some(knowledge) = self.knowledge
            && let Some(own) = knowledge.server_for(&query.project_id, &query.owner).await?
        {
            // One that the person has with this name is about something else, or is the same one.
            connected.retain(|other| other.id != own.id);
            connected.push(own);
        }
        Ok(connected)
    }

    async fn connect(
        &self,
        server: &McpServerConfig,
        reader: McpSecretReader<'_>,
    ) -> Result<Option<ConnectedMcpServer>, PortError> {
        let refused = |code| PortError::Refused { code, subject: server.display_name().to_owned() };
        let result = self
            .checks
            .find(server)
            .await?
            .map(|check| check.result)
            .filter(|result| result.failure_kind().is_none())
            .ok_or_else(|| refused(NOT_READY))?;
        let (allowed, others): (Vec<_>, Vec<_>) =
            result.tools().iter().partition(|tool| server.tool_policy().allows(tool));
        if allowed.is_empty() {
            return Ok(None);
        }
        let transport = match self.resolver.resolve(server, reader).await {
            Err(PortError::NotFound(_) | PortError::Unauthorized(_)) => {
                return Err(refused(SECRET_UNAVAILABLE));
            }
            other => other?,
        };
        let names = |tools: Vec<&domain::McpToolSummary>| {
            tools.into_iter().map(|tool| tool.name().to_owned()).collect()
        };
        Ok(Some(ConnectedMcpServer {
            id: server.id().clone(),
            transport,
            allowed_tools: names(allowed),
            refused_tools: names(others),
        }))
    }
}

#[cfg(test)]
#[path = "connect_mcp_servers_test.rs"]
mod handler_test;
