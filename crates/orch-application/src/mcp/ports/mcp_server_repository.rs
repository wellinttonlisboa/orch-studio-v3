//! [`McpServerRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{McpServerConfig, McpServerId, McpServerScope};

use crate::shared::ports::PortError;

/// Lists and persists MCP server definitions by scope.
#[async_trait]
pub trait McpServerRepository: Send + Sync {
    /// Lists servers for a scope (global or project).
    async fn list(&self, scope: &McpServerScope) -> Result<Vec<McpServerConfig>, PortError>;

    /// Finds one server by id within a scope.
    async fn get(
        &self,
        scope: &McpServerScope,
        id: &McpServerId,
    ) -> Result<Option<McpServerConfig>, PortError>;

    /// Inserts or replaces a server row.
    async fn save(&self, config: &McpServerConfig) -> Result<(), PortError>;

    /// Deletes a server when present.
    async fn delete(&self, scope: &McpServerScope, id: &McpServerId) -> Result<(), PortError>;
}
