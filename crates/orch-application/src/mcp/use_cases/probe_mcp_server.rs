//! Probe MCP server use case.

use super::mcp_transport_input::McpTransportInput;
use crate::mcp::ports::McpProbePort;
use crate::mcp::use_cases::transport_from_input::transport_from_input;
use crate::shared::ports::PortError;
use orch_domain::McpProbeResult;

/// Probes an MCP transport without persisting it.
pub struct ProbeMcpServerQuery {
    /// Transport definition.
    pub transport: McpTransportInput,
}

/// Probe outcome.
/// Result payload.
pub struct ProbeMcpServerOutput {
    /// Initialize + tools/list summary.
    pub result: McpProbeResult,
}

/// Runs an MCP connectivity probe.
pub struct ProbeMcpServerHandler<'a> {
    probe: &'a dyn McpProbePort,
}

impl<'a> ProbeMcpServerHandler<'a> {
    /// Creates the handler.
    pub const fn new(probe: &'a dyn McpProbePort) -> Self {
        Self { probe }
    }

    /// Probes the given transport.
    pub async fn handle(
        &self,
        query: ProbeMcpServerQuery,
    ) -> Result<ProbeMcpServerOutput, PortError> {
        let transport = transport_from_input(&query.transport)?;
        let result = self.probe.probe(&transport).await?;
        Ok(ProbeMcpServerOutput { result })
    }
}
