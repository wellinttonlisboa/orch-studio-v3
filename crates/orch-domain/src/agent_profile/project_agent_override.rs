//! [`ProjectAgentOverride`] per-project TOML override fragment.

use crate::AgentKindSlug;

use super::agent_profile_slug::AgentProfileSlug;
use super::model_id::ModelId;
use super::permission_ceiling::PermissionCeiling;
use super::reasoning_effort::ReasoningEffort;
use super::stage_binding::StageBinding;

/// Optional overrides stored at `.orch-v3/agents/<slug>.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectAgentOverride {
    /// Profile slug being overridden.
    pub slug: AgentProfileSlug,
    /// CLI provider override.
    pub provider_id: Option<AgentKindSlug>,
    /// Model override.
    pub model_id: Option<ModelId>,
    /// Reasoning effort override.
    pub reasoning_effort: Option<ReasoningEffort>,
    /// Permission ceiling override.
    pub permission_ceiling: Option<PermissionCeiling>,
    /// Stage bindings override.
    pub stage_bindings: Option<Vec<StageBinding>>,
    /// Skill id override list.
    pub skill_ids: Option<Vec<String>>,
    /// MCP server allowlist override.
    pub allowed_mcp_servers: Option<Vec<String>>,
    /// System instructions override.
    pub system_instructions: Option<String>,
}

impl ProjectAgentOverride {
    /// Creates an empty override shell for a slug.
    pub fn empty(slug: AgentProfileSlug) -> Self {
        Self {
            slug,
            provider_id: None,
            model_id: None,
            reasoning_effort: None,
            permission_ceiling: None,
            stage_bindings: None,
            skill_ids: None,
            allowed_mcp_servers: None,
            system_instructions: None,
        }
    }

    #[must_use]
    /// Returns `slug`.
    pub fn slug(&self) -> &AgentProfileSlug {
        &self.slug
    }

    #[must_use]
    /// Returns `provider_id`.
    pub fn provider_id(&self) -> Option<&AgentKindSlug> {
        self.provider_id.as_ref()
    }

    #[must_use]
    /// Returns `model_id`.
    pub fn model_id(&self) -> Option<&ModelId> {
        self.model_id.as_ref()
    }

    #[must_use]
    /// Returns `reasoning_effort`.
    pub const fn reasoning_effort(&self) -> Option<ReasoningEffort> {
        self.reasoning_effort
    }

    #[must_use]
    /// Returns `permission_ceiling`.
    pub const fn permission_ceiling(&self) -> Option<PermissionCeiling> {
        self.permission_ceiling
    }

    #[must_use]
    /// Returns `stage_bindings`.
    pub fn stage_bindings(&self) -> Option<&[StageBinding]> {
        self.stage_bindings.as_deref()
    }

    #[must_use]
    /// Returns `skill_ids`.
    pub fn skill_ids(&self) -> Option<&[String]> {
        self.skill_ids.as_deref()
    }

    #[must_use]
    /// Returns `allowed_mcp_servers`.
    pub fn allowed_mcp_servers(&self) -> Option<&[String]> {
        self.allowed_mcp_servers.as_deref()
    }

    #[must_use]
    /// Returns `system_instructions`.
    pub fn system_instructions(&self) -> Option<&str> {
        self.system_instructions.as_deref()
    }

    /// True when at least one field is set.
    #[must_use]
    pub fn has_overrides(&self) -> bool {
        self.provider_id.is_some()
            || self.model_id.is_some()
            || self.reasoning_effort.is_some()
            || self.permission_ceiling.is_some()
            || self.stage_bindings.is_some()
            || self.skill_ids.is_some()
            || self.allowed_mcp_servers.is_some()
            || self.system_instructions.is_some()
    }
}
