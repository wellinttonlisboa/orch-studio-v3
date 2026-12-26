//! [`McpServerRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{McpServerConfig, McpServerId, McpServerScope};

use crate::shared::ports::PortError;

/// Change made to a stored server while nobody else can write it.
pub type McpServerChange<'a> = Box<dyn FnOnce(&mut McpServerConfig) + Send + 'a>;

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

    /// Changes a stored server in one step; does nothing when it is gone.
    async fn change(
        &self,
        scope: &McpServerScope,
        id: &McpServerId,
        change: McpServerChange<'_>,
    ) -> Result<(), PortError>;

    /// Deletes a server when present.
    async fn delete(&self, scope: &McpServerScope, id: &McpServerId) -> Result<(), PortError>;
}
