//! [`AgentProfileParams`] construction input for the profile aggregate.

use crate::AgentKindSlug;

use super::agent_profile_id::AgentProfileId;
use super::agent_profile_slug::AgentProfileSlug;
use super::model_id::ModelId;
use super::permission_ceiling::PermissionCeiling;
use super::reasoning_effort::ReasoningEffort;
use super::stage_binding::StageBinding;

/// Validated fields required to construct an agent profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentProfileParams {
    /// Stable id.
    pub id: AgentProfileId,
    /// URL / override slug.
    pub slug: AgentProfileSlug,
    /// Display name.
    pub name: String,
    /// Role subtitle.
    pub role: String,
    /// Active CLI provider.
    pub provider_id: AgentKindSlug,
    /// Selected model.
    pub model_id: ModelId,
    /// Reasoning depth.
    pub reasoning_effort: ReasoningEffort,
    /// Autonomy ceiling.
    pub permission_ceiling: PermissionCeiling,
    /// Journey stage bindings.
    pub stage_bindings: Vec<StageBinding>,
    /// Linked skill slugs.
    pub skill_ids: Vec<String>,
    /// Allowed MCP server ids.
    pub allowed_mcp_servers: Vec<String>,
    /// Optional system instructions.
    pub system_instructions: Option<String>,
    /// Built-in seed flag.
    pub is_builtin: bool,
}
