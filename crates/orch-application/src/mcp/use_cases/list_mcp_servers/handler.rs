//! [`ListMcpServersHandler`].

use super::output::ListMcpServersOutput;
use super::query::ListMcpServersQuery;
use crate::mcp::ports::McpServerRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::McpServerScope;

/// Lists configured MCP servers.
pub struct ListMcpServersHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn McpServerRepository,
}

impl<'a> ListMcpServersHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn McpServerRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Returns servers after validating project scope when needed.
    pub async fn handle(
        &self,
        query: ListMcpServersQuery,
    ) -> Result<ListMcpServersOutput, PortError> {
        let scope = query.scope.resolve()?;
        if let McpServerScope::Project(ref id) = scope {
            if self.projects.find_by_id(id).await?.is_none() {
                return Err(PortError::Validation("project not found".into()));
            }
        }
        let servers = self.repo.list(&scope).await?;
        Ok(ListMcpServersOutput { servers })
    }
}
