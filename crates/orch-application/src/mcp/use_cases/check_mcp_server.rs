//! Check MCP server use case.

use crate::mcp::ports::{McpCheckRepository, McpProbePort};
use crate::mcp::services::{McpSecretReader, McpServerLocator, McpTransportResolver};
use crate::mcp::use_cases::McpScopeInput;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use orch_domain::{McpCheck, McpProbeFailure, McpProbeResult, McpServerConfig};

/// Asks a stored server for its tools.
pub struct CheckMcpServerQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Server id.
    pub server_id: String,
}

/// A checked server and its answer.
pub struct CheckMcpServerOutput {
    /// Stored definition.
    pub server: McpServerConfig,
    /// What it answered.
    pub check: McpCheck,
}

/// Checks a server because a person asked, and remembers the answer. Agents only get servers
/// checked this way, so a definition that arrives through the repository starts nothing by itself.
pub struct CheckMcpServerHandler<'a> {
    locator: McpServerLocator<'a>,
    resolver: McpTransportResolver<'a>,
    probe: &'a dyn McpProbePort,
    checks: &'a dyn McpCheckRepository,
    clock: &'a dyn Clock,
}

impl<'a> CheckMcpServerHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        locator: McpServerLocator<'a>,
        resolver: McpTransportResolver<'a>,
        probe: &'a dyn McpProbePort,
        checks: &'a dyn McpCheckRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { locator, resolver, probe, checks, clock }
    }

    /// Returns what the server answered.
    pub async fn handle(
        &self,
        query: CheckMcpServerQuery,
    ) -> Result<CheckMcpServerOutput, PortError> {
        let server = self.locator.find(&query.scope, &query.server_id).await?;
        let result = match self.resolver.resolve(&server, McpSecretReader::Person).await {
            Ok(transport) => explained(&server, self.probe.probe(&transport).await?),
            Err(PortError::NotFound(place)) => {
                return Err(PortError::Refused {
                    code: "mcp.secret_unavailable",
                    subject: place.subject().to_owned(),
                });
            }
            Err(PortError::Unauthorized(_)) => {
                explained(&server, McpProbeResult::failure(McpProbeFailure::NeedsSignIn, ""))
            }
            Err(error) => return Err(error),
        };
        let check = McpCheck { result, checked_at_unix_ms: domain_unix_ms(self.clock)? };
        self.checks.save(&server, &check).await?;
        Ok(CheckMcpServerOutput { server, check })
    }
}

/// A server that has its own key and still wants a sign-in refused that key.
fn explained(server: &McpServerConfig, result: McpProbeResult) -> McpProbeResult {
    let has_own_key = server.transport().credentials().next().is_some();
    if has_own_key && result.failure_kind() == Some(McpProbeFailure::NeedsSignIn) {
        let detail = result.detail().unwrap_or_default();
        return McpProbeResult::failure(McpProbeFailure::Rejected, detail);
    }
    result
}
