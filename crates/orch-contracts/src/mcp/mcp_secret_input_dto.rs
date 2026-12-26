//! MCP credential input DTO.

use std::fmt;

use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// A credential typed for a server.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpSecretInputDto {
    /// Environment variable or header that reads it.
    pub entry: String,
    /// The value; it goes to the vault.
    pub value: String,
}

impl fmt::Debug for McpSecretInputDto {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "McpSecretInputDto({}, ***)", self.entry)
    }
}
