//! Create/update agent profile body.

use serde::Deserialize;
use specta::Type;
use utoipa::ToSchema;

/// Create or replace a global agent profile.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, ToSchema)]
pub struct SaveAgentProfileBody {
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
}
