//! MCP server switch DTO.

use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Turns a server on or off for the agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpServerSwitchDto {
    /// New state.
    pub enabled: bool,
}
