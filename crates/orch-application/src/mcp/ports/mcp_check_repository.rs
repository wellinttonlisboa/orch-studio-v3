//! [`McpCheckRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{McpCheck, McpServerConfig};

use crate::shared::ports::PortError;

/// Remembers, on this machine, what each server answered. A check belongs to the connection it
/// was made with: when that changes, the server counts as never checked.
#[async_trait]
pub trait McpCheckRepository: Send + Sync {
    /// Last check of the server with its current connection.
    async fn find(&self, server: &McpServerConfig) -> Result<Option<McpCheck>, PortError>;

    /// Replaces the last check.
    async fn save(&self, server: &McpServerConfig, check: &McpCheck) -> Result<(), PortError>;

    /// Forgets the last check.
    async fn forget(&self, server: &McpServerConfig) -> Result<(), PortError>;
}
