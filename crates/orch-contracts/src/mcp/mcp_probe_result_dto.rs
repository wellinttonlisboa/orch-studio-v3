//! MCP probe result DTO.

use orch_domain::{McpProbeResult, McpToolPolicy};
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

use super::mcp_tool_dto::McpToolDto;

/// What a server answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpProbeResultDto {
    /// Translatable reason when it did not work.
    pub failure: Option<String>,
    /// What the system or the server said, untranslated.
    pub detail: Option<String>,
    /// Tools it offers.
    pub tools: Vec<McpToolDto>,
}

impl McpProbeResultDto {
    /// Answer with the tools as `policy` leaves them.
    #[must_use]
    pub fn new(result: &McpProbeResult, policy: &McpToolPolicy) -> Self {
        Self {
            failure: result.failure_kind().map(|failure| failure.code().to_owned()),
            detail: result.detail().map(str::to_owned),
            tools: result.tools().iter().map(|tool| McpToolDto::new(tool, policy)).collect(),
        }
    }
}
