//! [`McpServerLocator`].

use orch_domain::{McpServerConfig, McpServerId, McpServerScope, McpTransport};

use crate::mcp::ports::McpServerRepository;
use crate::mcp::use_cases::{McpScopeInput, validate_project_for_scope};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Finds the server a request is about.
#[derive(Clone, Copy)]
pub struct McpServerLocator<'a> {
    projects: &'a dyn ProjectRepository,
    servers: &'a dyn McpServerRepository,
}

impl<'a> McpServerLocator<'a> {
    /// Creates the service.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        servers: &'a dyn McpServerRepository,
    ) -> Self {
        Self { projects, servers }
    }

    /// Repository behind the locator.
    #[must_use]
    pub const fn servers(&self) -> &'a dyn McpServerRepository {
        self.servers
    }

    /// Scope of a request, once its project is known to exist.
    pub async fn scope(&self, scope: &McpScopeInput) -> Result<McpServerScope, PortError> {
        let scope = scope.resolve()?;
        validate_project_for_scope(self.projects, &scope).await?;
        Ok(scope)
    }

    /// Id written by a person.
    pub fn id(raw: &str) -> Result<McpServerId, PortError> {
        McpServerId::new(raw)
            .map_err(|_| PortError::Refused { code: "mcp.invalid_id", subject: raw.to_owned() })
    }

    /// The server, or `NotFound`.
    pub async fn find(
        &self,
        scope: &McpScopeInput,
        id: &str,
    ) -> Result<McpServerConfig, PortError> {
        let scope = self.scope(scope).await?;
        self.servers
            .get(&scope, &Self::id(id)?)
            .await?
            .ok_or_else(|| PortError::missing("mcp.not_found", id))
    }

    /// Address of a remote server; a local program has nobody to sign in to.
    pub async fn address(&self, scope: &McpScopeInput, id: &str) -> Result<String, PortError> {
        match self.find(scope, id).await?.transport() {
            McpTransport::Http { url, .. } => Ok(url.clone()),
            McpTransport::Stdio { .. } => {
                Err(PortError::Refused { code: "mcp.sign_in_unsupported", subject: id.to_owned() })
            }
        }
    }
}
