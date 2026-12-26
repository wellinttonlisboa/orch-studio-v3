//! Effective project profile wire type.

use orch_domain::EffectiveAgentProfile;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

use super::agent_profile_dto::AgentProfileDto;

/// Resolved profile for a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct EffectiveAgentProfileDto {
    /// `profile` on the wire.
    pub profile: AgentProfileDto,
    /// `source` on the wire.
    pub source: String,
}

impl From<EffectiveAgentProfile> for EffectiveAgentProfileDto {
    fn from(value: EffectiveAgentProfile) -> Self {
        Self {
            profile: AgentProfileDto::from(value.profile()),
            source: value.source().as_str().to_owned(),
        }
    }
}
