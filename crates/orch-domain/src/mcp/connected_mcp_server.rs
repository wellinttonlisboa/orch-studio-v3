//! [`ConnectedMcpServer`].

use std::fmt;

use super::mcp_server_id::McpServerId;
use super::mcp_transport::McpTransport;

/// A server ready to be handed to one agent run, with its secrets in place.
#[derive(Clone, PartialEq, Eq)]
pub struct ConnectedMcpServer {
    /// Name the agent sees.
    pub id: McpServerId,
    /// Connection with every vault reference resolved.
    pub transport: McpTransport,
}

impl fmt::Debug for ConnectedMcpServer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ConnectedMcpServer({}, ***)", self.id.as_str())
    }
}
