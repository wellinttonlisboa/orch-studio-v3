//! MCP tool DTO.

use orch_domain::{McpToolPolicy, McpToolSummary};
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Tool a server offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpToolDto {
    /// Tool name.
    pub name: String,
    /// What the server says about it.
    pub description: Option<String>,
    /// `read` or `write`.
    pub access: String,
    /// Whether the agents may call it.
    pub allowed: bool,
}

impl McpToolDto {
    /// Tool as the policy of its server leaves it.
    #[must_use]
    pub fn new(tool: &McpToolSummary, policy: &McpToolPolicy) -> Self {
        Self {
            name: tool.name().to_owned(),
            description: tool.description().map(str::to_owned),
            access: tool.access().as_str().to_owned(),
            allowed: policy.allows(tool),
        }
    }
}
