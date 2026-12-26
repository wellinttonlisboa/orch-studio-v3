//! MCP server overview DTO.

use orch_application::mcp::use_cases::McpServerOverview;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

use super::mcp_key_dto::McpKeyDto;
use super::mcp_probe_result_dto::McpProbeResultDto;
use super::mcp_server_dto::McpServerDto;
use super::mcp_session_dto::McpSessionDto;

/// A server and how it stands on this machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpServerOverviewDto {
    /// Stored definition.
    pub server: McpServerDto,
    /// `ready`, `off`, `missing_key`, `needs_sign_in`, `unchecked` or `failed`.
    pub status: String,
    /// Credentials it reads from the vault.
    pub keys: Vec<McpKeyDto>,
    /// Last answer with the current connection.
    pub check: Option<McpProbeResultDto>,
    /// When it answered, in Unix milliseconds.
    pub checked_at_unix_ms: Option<i64>,
    /// Who signed in.
    pub session: Option<McpSessionDto>,
}

impl From<McpServerOverview> for McpServerOverviewDto {
    fn from(value: McpServerOverview) -> Self {
        let policy = value.server.tool_policy();
        Self {
            status: value.status.as_str().to_owned(),
            keys: value
                .keys
                .into_iter()
                .map(|key| McpKeyDto { entry: key.entry, kept: key.kept })
                .collect(),
            check: value.check.as_ref().map(|check| McpProbeResultDto::new(&check.result, policy)),
            checked_at_unix_ms: value.check.as_ref().map(|check| check.checked_at_unix_ms),
            session: value.session.map(McpSessionDto::from),
            server: McpServerDto::from(value.server),
        }
    }
}
