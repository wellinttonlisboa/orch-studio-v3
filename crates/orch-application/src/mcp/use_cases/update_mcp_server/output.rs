//! Query output.

use orch_domain::McpServerConfig;

/// Updated server row.
pub struct UpdateMcpServerOutput {
    /// Persisted configuration.
    pub server: McpServerConfig,
}
