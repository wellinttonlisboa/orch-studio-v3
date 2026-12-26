//! MCP catalog input DTO.

use orch_domain::McpCatalogInput;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// A value a recommended server asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpCatalogInputDto {
    /// Stable id.
    pub id: String,
    /// Whether it goes to the vault.
    pub secret: bool,
    /// Whether the server cannot work without it.
    pub required: bool,
}

impl From<&McpCatalogInput> for McpCatalogInputDto {
    fn from(value: &McpCatalogInput) -> Self {
        Self { id: value.id.clone(), secret: value.secret, required: value.required }
    }
}
