//! Save override request body.

use serde::Deserialize;
use specta::Type;
use utoipa::ToSchema;

/// Partial override payload.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, ToSchema)]
pub struct ProjectAgentOverrideBody {
    /// `provider_id` on the wire.
    pub provider_id: Option<String>,
    /// `model_id` on the wire.
    pub model_id: Option<String>,
    /// `reasoning_effort` on the wire.
    pub reasoning_effort: Option<String>,
    /// `permission_ceiling` on the wire.
    pub permission_ceiling: Option<String>,
    /// `stage_bindings` on the wire.
    pub stage_bindings: Option<Vec<String>>,
    /// `skill_ids` on the wire.
    pub skill_ids: Option<Vec<String>>,
    /// `allowed_mcp_servers` on the wire.
    pub allowed_mcp_servers: Option<Vec<String>>,
    /// `system_instructions` on the wire.
    pub system_instructions: Option<String>,
}
