//! [`AgentProvider`] outbound port.

use async_trait::async_trait;
use domain::{AgentCapabilities, AgentDistribution, AgentKind, DetectedAgent};

use crate::shared::ports::PortError;

/// Probes one agent CLI installation.
#[async_trait]
pub trait AgentProvider: Send + Sync {
    /// Kind metadata (includes ordinal).
    fn kind(&self) -> &AgentKind;

    /// Capabilities when installed.
    fn declared_capabilities(&self) -> AgentCapabilities;

    /// Where the CLI comes from. None for one that nobody publishes.
    fn distribution(&self) -> Option<AgentDistribution> {
        None
    }

    /// Host detection probe.
    async fn detect(&self) -> Result<DetectedAgent, PortError>;
}
