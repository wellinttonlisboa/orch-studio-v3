//! MCP servers.

use super::Runtime;
use super::foundation::Foundation;
use super::project::ProjectPorts;
use super::test_doubles::TestDoubles;
use super::vault::VaultPorts;
use application::mcp::ports::{
    McpCatalog, McpCheckRepository, McpKnowledgeExposureRepository, McpProbePort, McpRegistry,
    McpServerRepository, McpSessions, McpSignInFlow,
};
use application::mcp::services::{McpCredentialVault, McpServerLocator, McpTransportResolver};
use application::mcp::use_cases::ConnectMcpServersHandler;
use application::shared::ports::PortError;
use infrastructure::mcp::{
    BrowserMcpSignIn, BuiltinMcpCatalog, FileMcpKnowledgeExposureRepository,
    FileMcpServerRepository, HttpMcpRegistry, JsonRpcMcpClient, OAuthMcpSessions,
    SqliteMcpCheckRepository,
};
use std::sync::Arc;

/// MCP servers.
pub(super) struct McpPorts {
    pub(super) servers: Arc<dyn McpServerRepository>,
    pub(super) probe: Arc<dyn McpProbePort>,
    pub(super) catalog: Arc<dyn McpCatalog>,
    pub(super) registry: Arc<dyn McpRegistry>,
    pub(super) checks: Arc<dyn McpCheckRepository>,
    pub(super) sessions: Arc<dyn McpSessions>,
    pub(super) sign_in: Arc<dyn McpSignInFlow>,
    pub(super) knowledge_exposure: Arc<dyn McpKnowledgeExposureRepository>,
}

impl McpPorts {
    pub(super) fn wire(
        base: &Foundation,
        project: &ProjectPorts,
        vault: &VaultPorts,
        doubles: &TestDoubles,
    ) -> Result<Self, PortError> {
        let servers: Arc<dyn McpServerRepository> =
            Arc::new(FileMcpServerRepository::new(&base.config_dir, Arc::clone(&project.projects)));
        let probe: Arc<dyn McpProbePort> = Arc::new(JsonRpcMcpClient);
        let catalog: Arc<dyn McpCatalog> = Arc::new(BuiltinMcpCatalog::new());
        let registry: Arc<dyn McpRegistry> = match &doubles.mcp_registry {
            Some(double) => Arc::clone(double),
            None => Arc::new(HttpMcpRegistry::official()?),
        };
        let checks: Arc<dyn McpCheckRepository> =
            Arc::new(SqliteMcpCheckRepository::new(base.database.clone()));
        let knowledge_exposure: Arc<dyn McpKnowledgeExposureRepository> =
            Arc::new(FileMcpKnowledgeExposureRepository::new(Arc::clone(&project.projects)));
        let mcp_oauth = Arc::new(OAuthMcpSessions::new(
            base.database.clone(),
            Arc::clone(&vault.secret_store),
            Arc::clone(&base.clock),
        )?);
        let sign_in: Arc<dyn McpSignInFlow> =
            Arc::new(BrowserMcpSignIn::new(Arc::clone(&mcp_oauth)));
        let sessions: Arc<dyn McpSessions> = mcp_oauth;
        Ok(Self {
            servers,
            probe,
            catalog,
            registry,
            checks,
            sessions,
            sign_in,
            knowledge_exposure,
        })
    }
}

impl Runtime {
    /// MCP server definitions repository.
    #[must_use]
    pub fn mcp_servers(&self) -> &dyn McpServerRepository {
        self.mcp.servers.as_ref()
    }

    /// MCP transport probe port.
    #[must_use]
    pub fn mcp_probe(&self) -> &dyn McpProbePort {
        self.mcp.probe.as_ref()
    }

    /// Recommended MCP servers.
    #[must_use]
    pub fn mcp_catalog(&self) -> &dyn McpCatalog {
        self.mcp.catalog.as_ref()
    }

    /// Public registry of MCP servers.
    #[must_use]
    pub fn mcp_registry(&self) -> &dyn McpRegistry {
        self.mcp.registry.as_ref()
    }

    /// What each MCP server answered on this machine.
    #[must_use]
    pub fn mcp_checks(&self) -> &dyn McpCheckRepository {
        self.mcp.checks.as_ref()
    }

    /// Who is signed in to each remote MCP server.
    #[must_use]
    pub fn mcp_sessions(&self) -> &dyn McpSessions {
        self.mcp.sessions.as_ref()
    }

    /// Browser sign-in to remote MCP servers.
    #[must_use]
    pub fn mcp_sign_in(&self) -> &dyn McpSignInFlow {
        self.mcp.sign_in.as_ref()
    }

    /// Finds the MCP server a request is about.
    #[must_use]
    pub fn mcp_locator(&self) -> McpServerLocator<'_> {
        McpServerLocator::new(self.projects(), self.mcp_servers())
    }

    /// Credentials typed for MCP servers.
    #[must_use]
    pub fn mcp_vault(&self) -> McpCredentialVault<'_> {
        McpCredentialVault::new(self.secret_store(), self.secret_metadata(), self.clock())
    }

    /// Puts credentials and sign-ins in MCP connections.
    #[must_use]
    pub fn mcp_resolver(&self) -> McpTransportResolver<'_> {
        McpTransportResolver::new(self.secret_store(), self.secret_metadata(), self.mcp_sessions())
    }

    /// Gathers the MCP servers of an agent run.
    #[must_use]
    pub fn connect_mcp_servers(&self) -> ConnectMcpServersHandler<'_> {
        ConnectMcpServersHandler::new(self.mcp_servers(), self.mcp_checks(), self.mcp_resolver())
            .with_knowledge(self.agent_search())
    }

    /// MCP knowledge exposure policy repository.
    #[must_use]
    pub fn mcp_knowledge_exposure(&self) -> &dyn McpKnowledgeExposureRepository {
        self.mcp.knowledge_exposure.as_ref()
    }
}
