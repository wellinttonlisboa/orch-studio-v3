//! MCP server switch DTO.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Turns a server on or off for the agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct McpServerSwitchDto {
    /// New state.
    pub enabled: bool,
}
