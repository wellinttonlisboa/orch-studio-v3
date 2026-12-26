//! MCP catalog add DTO.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Adds a recommended server.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpCatalogAddDto {
    /// Id in the catalog.
    pub entry_id: String,
    /// Typed values, by input id; the secret ones go to the vault.
    pub values: BTreeMap<String, String>,
}

impl fmt::Debug for McpCatalogAddDto {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "McpCatalogAddDto({}, ***)", self.entry_id)
    }
}
