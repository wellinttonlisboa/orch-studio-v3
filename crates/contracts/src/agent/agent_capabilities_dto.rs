//! Agent capability flags transport contract.

use domain::AgentCapabilities;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Capability flags for clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentCapabilitiesDto {
    /// Hooks.
    pub hooks: bool,
    /// Token streaming.
    pub token_stream: bool,
    /// Terminal.
    pub terminal: bool,
    /// Rule sync.
    pub rule_sync: bool,
    /// MCP.
    pub mcp: bool,
    /// Headless.
    pub headless: bool,
    /// Pictures with the prompt.
    pub images: bool,
}

impl From<AgentCapabilities> for AgentCapabilitiesDto {
    fn from(value: AgentCapabilities) -> Self {
        Self {
            hooks: value.contains(AgentCapabilities::HOOKS),
            token_stream: value.contains(AgentCapabilities::TOKEN_STREAM),
            terminal: value.contains(AgentCapabilities::TERMINAL),
            rule_sync: value.contains(AgentCapabilities::RULE_SYNC),
            mcp: value.contains(AgentCapabilities::MCP),
            headless: value.contains(AgentCapabilities::HEADLESS),
            images: value.contains(AgentCapabilities::IMAGES),
        }
    }
}
