//! Query input.

use super::super::mcp_transport_input::McpTransportInput;

/// Probes an MCP transport without persisting it.
pub struct ProbeMcpServerQuery {
    /// Transport definition.
    pub transport: McpTransportInput,
}
