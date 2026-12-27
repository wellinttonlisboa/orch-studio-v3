//! MCP registry page DTO.

use application::mcp::use_cases::SearchMcpRegistryOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::mcp_registry_server_dto::McpRegistryServerDto;

/// Servers that the registry found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct McpRegistryPageDto {
    /// Recommended ones first.
    pub servers: Vec<McpRegistryServerDto>,
    /// Given back to get the next page.
    pub next: Option<String>,
}

impl From<SearchMcpRegistryOutput> for McpRegistryPageDto {
    fn from(value: SearchMcpRegistryOutput) -> Self {
        Self {
            servers: value.servers.into_iter().map(McpRegistryServerDto::from).collect(),
            next: value.next,
        }
    }
}
