//! [`DeleteMcpServerHandler`].

use super::query::DeleteMcpServerQuery;
use crate::mcp::ports::McpServerRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{McpServerId, McpServerScope};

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
        if let McpServerScope::Project(ref id) = scope {
            if self.projects.find_by_id(id).await?.is_none() {
                return Err(PortError::Validation("project not found".into()));
            }
        }
        let server_id =
            McpServerId::new(query.server_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.delete(&scope, &server_id).await
    }
}
