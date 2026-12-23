//! [`McpProbePort`] outbound port.

use async_trait::async_trait;
use orch_domain::{McpProbeResult, McpTransport};

use crate::shared::ports::PortError;

/// Probes MCP servers over stdio or HTTP.
#[async_trait]
pub trait McpProbePort: Send + Sync {
    /// Runs initialize + tools/list with timeouts.
    async fn probe(&self, transport: &McpTransport) -> Result<McpProbeResult, PortError>;
}
