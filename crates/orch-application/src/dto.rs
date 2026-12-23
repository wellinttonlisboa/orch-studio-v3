//! Serializable data transfer objects shared by HTTP, CLI, and IPC adapters.

use orch_domain::AgentCapabilities;
use serde::{Deserialize, Serialize};
use specta::Type;

/// High-level health enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatusDto {
    /// All mandatory subsystems reachable.
    Ok,
    /// Degraded but operational.
    Degraded,
    /// Unhealthy / unavailable.
    Unhealthy,
}

/// Capability flags exposed to clients (mirrors domain bitflags).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[allow(clippy::struct_excessive_bools)]
pub struct AgentCapabilitiesDto {
    /// Lifecycle hooks.
    pub hooks: bool,
    /// Streaming partial output.
    pub token_stream: bool,
    /// Terminal attach / spawn.
    pub terminal: bool,
    /// Workspace rule synchronization.
    pub rule_sync: bool,
    /// MCP / tool bridge.
    pub mcp: bool,
    /// Non-interactive / headless mode.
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

/// A detected agent CLI installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DetectedAgentDto {
    /// Stable kind key (`claude_code`, `cursor_cli`, …).
    pub kind: String,
    /// Display label for UI.
    pub display_name: String,
    /// Resolved executable path when found on PATH.
    pub executable_path: Option<String>,
    /// Parsed `--version` output when probing succeeded.
    pub version: Option<String>,
    /// Whether the binary was found.
    pub installed: bool,
    /// Declared capabilities for this adapter.
    pub capabilities: AgentCapabilitiesDto,
}

/// Registered project summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectDto {
    /// Stable project id.
    pub id: String,
    /// User-visible name.
    pub display_name: String,
    /// Absolute or user-relative workspace root.
    pub path: String,
}

/// Aggregate health snapshot for the studio backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SystemHealthDto {
    /// Semantic version of the Orch workspace.
    pub version: String,
    /// Overall status.
    pub status: HealthStatusDto,
    /// RFC3339 timestamp when the snapshot was produced.
    pub checked_at: String,
}

/// How the desktop shell reaches the backend (informational for UI).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum TransportKindDto {
    /// Tauri invoke IPC.
    TauriIpc,
    /// HTTP against `orch-server`.
    Http,
}
