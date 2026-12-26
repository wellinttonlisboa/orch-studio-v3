//! MCP server write input.

use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

use super::mcp_secret_input_dto::McpSecretInputDto;
use super::mcp_transport_dto::McpTransportDto;

/// Body for adding or updating an MCP server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpServerInputDto {
    /// Server id slug.
    pub id: String,
    /// Display name.
    pub display_name: String,
    /// Whether the entry is enabled.
    pub enabled: bool,
    /// Transport definition.
    pub transport: McpTransportDto,
    /// Credentials to keep in the vault.
    pub secrets: Vec<McpSecretInputDto>,
}
