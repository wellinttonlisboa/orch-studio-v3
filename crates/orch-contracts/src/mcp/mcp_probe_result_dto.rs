//! MCP probe result DTO.

use orch_domain::McpProbeResult;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

use super::mcp_tool_summary_dto::McpToolSummaryDto;

/// MCP probe response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpProbeResultDto {
    /// Whether the probe succeeded.
    pub ok: bool,
    /// Reported server name.
    pub server_name: Option<String>,
    /// Reported server version.
    pub server_version: Option<String>,
    /// Advertised tools.
    pub tools: Vec<McpToolSummaryDto>,
    /// Error message when `ok` is false.
    pub error_message: Option<String>,
}

impl From<McpProbeResult> for McpProbeResultDto {
    fn from(value: McpProbeResult) -> Self {
        Self {
            ok: value.ok(),
            server_name: value.server_name().map(str::to_owned),
            server_version: value.server_version().map(str::to_owned),
            tools: value.tools().iter().cloned().map(McpToolSummaryDto::from).collect(),
            error_message: value.error_message().map(str::to_owned),
        }
    }
}
