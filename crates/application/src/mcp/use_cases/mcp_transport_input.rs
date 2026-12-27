//! Shared transport payload for MCP write commands.

/// Wire-level transport definition for add/update commands.
pub struct McpTransportInput {
    /// `stdio` or `http`.
    pub kind: String,
    /// Stdio command (when kind is stdio).
    pub command: Option<String>,
    /// Stdio args.
    pub args: Vec<String>,
    /// Stdio env entries (`KEY=value`).
    pub env: Vec<String>,
    /// HTTP url.
    pub url: Option<String>,
    /// HTTP headers.
    pub headers: Vec<String>,
}
