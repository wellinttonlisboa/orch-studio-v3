//! [`CheckMcpServerOutput`].

use orch_domain::{McpCheck, McpServerConfig};

/// A checked server and its answer.
pub struct CheckMcpServerOutput {
    /// Stored definition.
    pub server: McpServerConfig,
    /// What it answered.
    pub check: McpCheck,
}
