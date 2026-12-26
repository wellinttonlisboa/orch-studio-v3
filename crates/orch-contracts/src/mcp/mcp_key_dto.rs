//! MCP credential DTO.

use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// A credential a server reads from the vault; its value is never sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpKeyDto {
    /// Environment variable or header.
    pub entry: String,
    /// Whether the vault has its value.
    pub kept: bool,
}
