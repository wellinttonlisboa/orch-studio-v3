//! [`AgentProfile`] global executable agent configuration aggregate.

use super::agent_profile_id::AgentProfileId;
use super::agent_profile_params::AgentProfileParams;
use super::agent_profile_slug::AgentProfileSlug;
use super::error::AgentProfileError;
use super::model_id::ModelId;
use super::permission_ceiling::PermissionCeiling;
use super::reasoning_effort::ReasoningEffort;
use crate::AgentKindSlug;
use crate::board::CardStage;

/// Global agent profile stored in SQLite (optionally overridden per project).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentProfile {
    id: AgentProfileId,
    slug: AgentProfileSlug,
    name: String,
    role: String,
    provider_id: AgentKindSlug,
    model_id: ModelId,
    reasoning_effort: ReasoningEffort,
    permission_ceiling: PermissionCeiling,
    stage_bindings: Vec<CardStage>,
    skill_ids: Vec<String>,
    allowed_mcp_servers: Vec<String>,
    system_instructions: Option<String>,
    is_builtin: bool,
}

impl AgentProfile {
    /// Creates a profile from validated params.
    pub fn from_params(params: AgentProfileParams) -> Result<Self, AgentProfileError> {
        if params.name.trim().is_empty() {
            return Err(AgentProfileError::InvalidField("name".into()));
        }
        // The app describes its own profiles, in the language of the person.
        if params.role.trim().is_empty() && !params.is_builtin {
            return Err(AgentProfileError::InvalidField("role".into()));
        }
        if params.stage_bindings.is_empty() {
            return Err(AgentProfileError::InvalidField("stage_bindings".into()));
        }
        Ok(Self {
            id: params.id,
            slug: params.slug,
            name: params.name,
            role: params.role,
            provider_id: params.provider_id,
            model_id: params.model_id,
            reasoning_effort: params.reasoning_effort,
            permission_ceiling: params.permission_ceiling,
            stage_bindings: params.stage_bindings,
            skill_ids: params.skill_ids,
            allowed_mcp_servers: params.allowed_mcp_servers,
            system_instructions: params.system_instructions,
            is_builtin: params.is_builtin,
        })
    }

    #[must_use]
    /// Returns `id`.
    pub fn id(&self) -> &AgentProfileId {
        &self.id
    }

    #[must_use]
    /// Returns `slug`.
    pub fn slug(&self) -> &AgentProfileSlug {
        &self.slug
    }

    #[must_use]
    /// Returns `name`.
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    /// Returns `role`.
    pub fn role(&self) -> &str {
        &self.role
    }

    #[must_use]
    /// Returns `provider_id`.
    pub fn provider_id(&self) -> &AgentKindSlug {
        &self.provider_id
    }

    #[must_use]
    /// Returns `model_id`.
    pub fn model_id(&self) -> &ModelId {
        &self.model_id
    }

    #[must_use]
    /// Returns `reasoning_effort`.
    pub const fn reasoning_effort(&self) -> ReasoningEffort {
        self.reasoning_effort
    }

    #[must_use]
    /// Returns `permission_ceiling`.
    pub const fn permission_ceiling(&self) -> PermissionCeiling {
        self.permission_ceiling
    }

    #[must_use]
    /// Returns `stage_bindings`.
    pub fn stage_bindings(&self) -> &[CardStage] {
        &self.stage_bindings
    }

    #[must_use]
    /// Returns `skill_ids`.
    pub fn skill_ids(&self) -> &[String] {
        &self.skill_ids
    }

    #[must_use]
    /// Returns `allowed_mcp_servers`.
    pub fn allowed_mcp_servers(&self) -> &[String] {
        &self.allowed_mcp_servers
    }

    #[must_use]
    /// Returns `system_instructions`.
    pub fn system_instructions(&self) -> Option<&str> {
        self.system_instructions.as_deref()
    }

    #[must_use]
    /// Returns `is_builtin`.
    pub const fn is_builtin(&self) -> bool {
        self.is_builtin
    }
}
