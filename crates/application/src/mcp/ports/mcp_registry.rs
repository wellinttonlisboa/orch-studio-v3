//! [`McpRegistry`] outbound port.

use async_trait::async_trait;
use domain::McpRegistryServer;

use crate::shared::ports::PortError;

/// Servers that the registry found, and where the next ones begin.
#[derive(Debug, Clone, Default)]
pub struct McpRegistryPage {
    /// The newest version of each server.
    pub servers: Vec<McpRegistryServer>,
    /// Given back to get the next page.
    pub next: Option<String>,
}

/// The public registry of MCP servers.
#[async_trait]
pub trait McpRegistry: Send + Sync {
    /// Servers with `text` in their names.
    async fn search(&self, text: &str, from: Option<&str>) -> Result<McpRegistryPage, PortError>;
}
