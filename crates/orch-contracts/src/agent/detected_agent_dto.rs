//! Agent detection transport contract.

use orch_domain::{AgentCapabilities, DetectedAgent};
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
        }
    }
}

/// Detected agent on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DetectedAgentDto {
    /// Kind slug.
    pub kind: String,
    /// Display label.
    pub display_name: String,
    /// Binary path when installed.
    pub executable_path: Option<String>,
    /// Version label.
    pub version: Option<String>,
    /// Installed flag.
    pub installed: bool,
    /// Capability flags.
    pub capabilities: AgentCapabilitiesDto,
}

impl From<DetectedAgent> for DetectedAgentDto {
    fn from(value: DetectedAgent) -> Self {
        Self {
            kind: value.kind().slug().as_str().to_owned(),
            display_name: value.kind().label().to_owned(),
            executable_path: value.executable_path().map(str::to_owned),
            version: value.version_label().map(str::to_owned),
            installed: value.installed(),
            capabilities: AgentCapabilitiesDto::from(value.capabilities()),
        }
    }
}
