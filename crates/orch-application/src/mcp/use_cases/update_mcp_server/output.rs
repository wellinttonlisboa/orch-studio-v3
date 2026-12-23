//! Query output.

use orch_domain::McpServerConfig;

/// Updated server row.
/// Result payload.
pub struct UpdateMcpServerOutput {
    /// Persisted configuration.
    pub server: McpServerConfig,
}
