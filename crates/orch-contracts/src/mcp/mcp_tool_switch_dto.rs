//! MCP tool switch DTO.

use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Allows or refuses one tool for the agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpToolSwitchDto {
    /// Tool name.
    pub tool: String,
    /// New state.
    pub allowed: bool,
}
