//! Query output.

use orch_domain::McpServerConfig;

/// Created server row.
pub struct AddMcpServerOutput {
    /// Persisted configuration.
    pub server: McpServerConfig,
}
