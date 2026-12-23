//! [`UpdateMcpServerHandler`].

use super::output::UpdateMcpServerOutput;
use super::query::UpdateMcpServerQuery;
use crate::mcp::ports::McpServerRepository;
use crate::mcp::use_cases::mcp_scope_input::validate_project_for_scope;
use crate::mcp::use_cases::transport_from_input::transport_from_input;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{McpServerConfig, McpServerId};

/// Replaces an MCP server configuration.
pub struct UpdateMcpServerHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn McpServerRepository,
}

impl<'a> UpdateMcpServerHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn McpServerRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Updates a server when it exists in the scope.
    pub async fn handle(
        &self,
        query: UpdateMcpServerQuery,
    ) -> Result<UpdateMcpServerOutput, PortError> {
        let scope = query.scope.resolve()?;
        validate_project_for_scope(self.projects, &scope).await?;
        let server_id =
            McpServerId::new(query.server_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.repo.get(&scope, &server_id).await?.is_none() {
            return Err(PortError::Validation("mcp server not found".into()));
        }
        let transport = transport_from_input(&query.transport)?;
        let server =
            McpServerConfig::new(server_id, query.display_name, scope, transport, query.enabled)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.save(&server).await?;
        Ok(UpdateMcpServerOutput { server })
    }
}
