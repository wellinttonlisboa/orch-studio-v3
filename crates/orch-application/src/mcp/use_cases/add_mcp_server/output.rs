//! Query output.

use orch_domain::McpServerConfig;

/// Created server row.
/// Result payload.
pub struct AddMcpServerOutput {
    /// Persisted configuration.
    pub server: McpServerConfig,
}
