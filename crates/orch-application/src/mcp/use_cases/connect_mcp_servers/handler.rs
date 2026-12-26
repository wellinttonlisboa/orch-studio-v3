//! [`ConnectMcpServersHandler`].

use orch_domain::{
    AgentProfileSlug, ConnectedMcpServer, McpServerConfig, McpServerScope, McpTransport,
    embedded_secret_ref, select_mcp_servers,
};

use super::query::ConnectMcpServersQuery;
use crate::mcp::ports::McpServerRepository;
use crate::shared::ports::PortError;
use crate::vault::use_cases::{ResolveAuthorizedSecretHandler, ResolveAuthorizedSecretQuery};

/// Code of a run stopped because a chosen server lacks its credential.
const SECRET_UNAVAILABLE: &str = "mcp.secret_unavailable";

/// Gathers the servers an agent run connects to and puts their secrets in place.
pub struct ConnectMcpServersHandler<'a> {
    servers: &'a dyn McpServerRepository,
    secrets: ResolveAuthorizedSecretHandler<'a>,
}

impl<'a> ConnectMcpServersHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        servers: &'a dyn McpServerRepository,
        secrets: ResolveAuthorizedSecretHandler<'a>,
    ) -> Self {
        Self { servers, secrets }
    }

    /// A server without its credential stops the run when the profile chose it, and is left out
    /// when it only came along with every other enabled server.
    pub async fn handle(
        &self,
        query: ConnectMcpServersQuery,
    ) -> Result<Vec<ConnectedMcpServer>, PortError> {
        let global = self.servers.list(&McpServerScope::Global).await?;
        let project = self.servers.list(&McpServerScope::Project(query.project_id)).await?;
        let mut connected = Vec::new();
        for server in select_mcp_servers(global, project, &query.allowed) {
            match self.with_secrets(&server, query.profile.as_ref()).await {
                Ok(transport) => {
                    connected.push(ConnectedMcpServer { id: server.id().clone(), transport });
                }
                Err(PortError::NotFound(_) | PortError::Unauthorized(_)) => {
                    if !query.allowed.is_empty() {
                        return Err(PortError::Refused {
                            code: SECRET_UNAVAILABLE,
                            subject: server.display_name().to_owned(),
                        });
                    }
                }
                Err(error) => return Err(error),
            }
        }
        Ok(connected)
    }

    async fn with_secrets(
        &self,
        server: &McpServerConfig,
        profile: Option<&AgentProfileSlug>,
    ) -> Result<McpTransport, PortError> {
        let mut transport = server.transport().clone();
        for text in transport.credentials_mut() {
            let mut resolved = String::new();
            let mut rest = text.as_str();
            while let Some((range, reference)) = embedded_secret_ref(rest) {
                let profile =
                    profile.ok_or_else(|| PortError::Unauthorized(reference.canonical()))?;
                let secret = self
                    .secrets
                    .handle(ResolveAuthorizedSecretQuery {
                        agent_profile_slug: profile.clone(),
                        scope: reference.scope().clone(),
                        key: reference.key().clone(),
                    })
                    .await?
                    .value;
                let secret = String::from_utf8(secret)
                    .map_err(|_| PortError::NotFound(reference.canonical()))?;
                resolved.push_str(&rest[..range.start]);
                resolved.push_str(&secret);
                rest = &rest[range.end..];
            }
            resolved.push_str(rest);
            *text = resolved;
        }
        Ok(transport)
    }
}
