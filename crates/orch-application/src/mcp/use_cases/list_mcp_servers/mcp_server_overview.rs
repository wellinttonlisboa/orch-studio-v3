//! [`McpServerOverview`].

use orch_domain::{McpCheck, McpServerConfig, McpServerStatus, McpSignInSession};

use crate::mcp::services::McpServerKey;

/// A server with what is known about it on this machine.
#[derive(Debug, Clone)]
pub struct McpServerOverview {
    /// Stored definition.
    pub server: McpServerConfig,
    /// Whether agents can use it.
    pub status: McpServerStatus,
    /// Credentials it reads from the vault.
    pub keys: Vec<McpServerKey>,
    /// Last check with the current connection.
    pub check: Option<McpCheck>,
    /// Who signed in, when someone did.
    pub session: Option<McpSignInSession>,
}
