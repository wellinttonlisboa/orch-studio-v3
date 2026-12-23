//! Agent detection transport contract.

use orch_domain::DetectedAgent;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::agent_capability_profile_dto::AgentCapabilityProfileDto;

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
    /// Capability profile.
    pub capability_profile: AgentCapabilityProfileDto,
}

impl From<DetectedAgent> for DetectedAgentDto {
    fn from(value: DetectedAgent) -> Self {
        Self {
            kind: value.kind().slug().as_str().to_owned(),
            display_name: value.kind().label().to_owned(),
            executable_path: value.executable_path().map(str::to_owned),
            version: value.version_label().map(str::to_owned),
            installed: value.installed(),
            capability_profile: AgentCapabilityProfileDto::from(value.capability_profile().clone()),
        }
    }
}
