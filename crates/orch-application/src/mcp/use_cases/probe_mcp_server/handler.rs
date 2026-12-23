//! [`ProbeMcpServerHandler`].

use super::output::ProbeMcpServerOutput;
use super::query::ProbeMcpServerQuery;
use crate::mcp::ports::McpProbePort;
use crate::mcp::use_cases::transport_from_input::transport_from_input;
use crate::shared::ports::PortError;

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
