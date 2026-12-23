//! [`DeleteMcpServerHandler`].

use super::query::DeleteMcpServerQuery;
use crate::mcp::ports::McpServerRepository;
use crate::mcp::use_cases::mcp_scope_input::validate_project_for_scope;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::McpServerId;

/// Removes an MCP server row.
pub struct DeleteMcpServerHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn McpServerRepository,
}

impl<'a> DeleteMcpServerHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn McpServerRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Deletes when present.
    pub async fn handle(&self, query: DeleteMcpServerQuery) -> Result<(), PortError> {
        let scope = query.scope.resolve()?;
        validate_project_for_scope(self.projects, &scope).await?;
        let server_id =
            McpServerId::new(query.server_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.delete(&scope, &server_id).await
    }
}
