//! MCP server DTO.

use orch_domain::McpServerConfig;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

use super::mcp_transport_dto::McpTransportDto;

/// MCP server configuration on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpServerDto {
    /// Server id slug.
    pub id: String,
    /// Display name.
    pub display_name: String,
    /// `global` or `project`.
    pub scope_kind: String,
    /// Project id when scoped.
    pub project_id: Option<String>,
    /// Whether the entry is enabled.
    pub enabled: bool,
    /// Transport definition.
    pub transport: McpTransportDto,
}

impl From<McpServerConfig> for McpServerDto {
    fn from(value: McpServerConfig) -> Self {
        let (scope_kind, project_id) = match value.scope() {
            orch_domain::McpServerScope::Global => ("global".to_owned(), None),
            orch_domain::McpServerScope::Project(id) => {
                ("project".to_owned(), Some(id.as_str().to_owned()))
            }
        };
        Self {
            id: value.id().as_str().to_owned(),
            display_name: value.display_name().to_owned(),
            scope_kind,
            project_id,
            enabled: value.enabled(),
            transport: McpTransportDto::from(value.transport()),
        }
    }
}
