//! [`AddMcpServerHandler`].

use super::output::AddMcpServerOutput;
use super::query::AddMcpServerQuery;
use crate::mcp::ports::McpServerRepository;
use crate::mcp::use_cases::mcp_scope_input::validate_project_for_scope;
use crate::mcp::use_cases::transport_from_input::transport_from_input;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{McpServerConfig, McpServerId};

/// Persists a new MCP server.
pub struct AddMcpServerHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn McpServerRepository,
}

impl<'a> AddMcpServerHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn McpServerRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Inserts a server when the id is unused in the scope.
    pub async fn handle(&self, query: AddMcpServerQuery) -> Result<AddMcpServerOutput, PortError> {
        let scope = query.scope.resolve()?;
        validate_project_for_scope(self.projects, &scope).await?;
        let server_id =
            McpServerId::new(query.server_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.repo.get(&scope, &server_id).await?.is_some() {
            return Err(PortError::Validation("mcp server id already exists".into()));
        }
        let transport = transport_from_input(&query.transport)?;
        let server =
            McpServerConfig::new(server_id, query.display_name, scope, transport, query.enabled)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.save(&server).await?;
        Ok(AddMcpServerOutput { server })
    }
}
