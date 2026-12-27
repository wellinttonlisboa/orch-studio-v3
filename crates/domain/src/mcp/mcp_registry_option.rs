//! [`McpRegistryOption`].

use super::mcp_registry_input::McpRegistryInput;
use super::mcp_registry_source::McpRegistrySource;
use super::mcp_transport::McpTransport;

/// One way to run a server of the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpRegistryOption {
    /// Where it comes from.
    pub source: McpRegistrySource,
    /// Connection, with `{{input}}` where a typed value goes.
    pub transport: McpTransport,
    /// Values that it asks for.
    pub inputs: Vec<McpRegistryInput>,
}
