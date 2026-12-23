//! [`ListMcpServersHandler`].

use super::output::ListMcpServersOutput;
use super::query::ListMcpServersQuery;
use crate::mcp::ports::McpServerRepository;
use crate::mcp::use_cases::mcp_scope_input::validate_project_for_scope;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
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
        validate_project_for_scope(self.projects, &scope).await?;
        let servers = self.repo.list(&scope).await?;
        Ok(ListMcpServersOutput { servers })
    }
}
