//! Capability profile transport contract.

use orch_domain::AgentCapabilityProfile;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::agent_capabilities_dto::AgentCapabilitiesDto;

/// Capability flags and probe metadata on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentCapabilityProfileDto {
    /// Capability flags.
    pub capabilities: AgentCapabilitiesDto,
    /// `probed` or `declared_fallback`.
    pub source: String,
    /// RFC3339 probe instant when source is probed.
    pub probed_at: Option<String>,
}

impl From<AgentCapabilityProfile> for AgentCapabilityProfileDto {
    fn from(value: AgentCapabilityProfile) -> Self {
        Self {
            capabilities: AgentCapabilitiesDto::from(value.capabilities()),
            source: value.source().as_str().to_owned(),
            probed_at: value.probed_at().map(str::to_owned),
        }
    }
}
