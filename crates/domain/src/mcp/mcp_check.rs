//! [`McpCheck`].

use super::mcp_probe_result::McpProbeResult;

/// Last time a server was asked for its tools on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCheck {
    /// What it answered.
    pub result: McpProbeResult,
    /// When, in Unix milliseconds.
    pub checked_at_unix_ms: i64,
}
