//! Global agent profile wire type.

use orch_domain::AgentProfile;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Global agent profile on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct AgentProfileDto {
    /// `id` on the wire.
    pub id: String,
    /// `slug` on the wire.
    pub slug: String,
    /// `name` on the wire.
    pub name: String,
    /// `role` on the wire.
    pub role: String,
    /// `provider_id` on the wire.
    pub provider_id: String,
    /// `model_id` on the wire.
    pub model_id: String,
    /// `reasoning_effort` on the wire.
    pub reasoning_effort: String,
    /// `permission_ceiling` on the wire.
    pub permission_ceiling: String,
    /// `stage_bindings` on the wire.
    pub stage_bindings: Vec<String>,
    /// `skill_ids` on the wire.
    pub skill_ids: Vec<String>,
    /// `allowed_mcp_servers` on the wire.
    pub allowed_mcp_servers: Vec<String>,
    /// `system_instructions` on the wire.
    pub system_instructions: Option<String>,
    /// `is_builtin` on the wire.
    pub is_builtin: bool,
}

impl From<AgentProfile> for AgentProfileDto {
    fn from(value: AgentProfile) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            slug: value.slug().as_str().to_owned(),
            name: value.name().to_owned(),
            role: value.role().to_owned(),
            provider_id: value.provider_id().as_str().to_owned(),
            model_id: value.model_id().as_str().to_owned(),
            reasoning_effort: value.reasoning_effort().as_str().to_owned(),
            permission_ceiling: value.permission_ceiling().as_str().to_owned(),
            stage_bindings: value.stage_bindings().iter().map(|s| s.as_str().to_owned()).collect(),
            skill_ids: value.skill_ids().to_vec(),
            allowed_mcp_servers: value.allowed_mcp_servers().to_vec(),
            system_instructions: value.system_instructions().map(ToOwned::to_owned),
            is_builtin: value.is_builtin(),
        }
    }
}

impl From<&AgentProfile> for AgentProfileDto {
    fn from(value: &AgentProfile) -> Self {
        Self::from(value.clone())
    }
}
