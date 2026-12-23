//! MCP tool summary DTO.

use orch_domain::McpToolSummary;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Tool metadata from `tools/list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpToolSummaryDto {
    /// Tool name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
}

impl From<McpToolSummary> for McpToolSummaryDto {
    fn from(value: McpToolSummary) -> Self {
        Self {
            name: value.name().to_owned(),
            description: value.description().map(str::to_owned),
        }
    }
}