//! Parses wire tokens into domain agent profile fields.

use orch_domain::agent::AgentError;
use orch_domain::{
    AgentKindSlug, AgentProfile, AgentProfileError, AgentProfileId, AgentProfileParams,
    AgentProfileSlug, ModelId, PermissionCeiling, ReasoningEffort, StageBinding,
};

use crate::shared::ports::PortError;

/// Input for create/update commands (string tokens from adapters).
pub struct AgentProfileFieldInput {
    /// Existing id when updating.
    pub id: Option<String>,
    /// Profile slug.
    pub slug: String,
    /// Display name.
    pub name: String,
    /// Role label.
    pub role: String,
    /// Provider slug token.
    pub provider_id: String,
    /// Model id token.
    pub model_id: String,
    /// Reasoning effort token.
    pub reasoning_effort: String,
    /// Permission ceiling token.
    pub permission_ceiling: String,
    /// Stage binding tokens.
    pub stage_bindings: Vec<String>,
    /// Skill id list.
    pub skill_ids: Vec<String>,
    /// MCP allowlist.
    pub allowed_mcp_servers: Vec<String>,
    /// Optional system instructions.
    pub system_instructions: Option<String>,
    /// Built-in flag from wire.
    pub is_builtin: bool,
}

impl AgentProfileFieldInput {
    /// Builds a domain aggregate from validated tokens.
    pub fn to_profile(self, existing: Option<&AgentProfile>) -> Result<AgentProfile, PortError> {
        let slug = AgentProfileSlug::new(self.slug).map_err(map_validation)?;
        if let Some(prev) = existing {
            if prev.slug() != &slug {
                return Err(PortError::Validation("slug cannot change".into()));
            }
            if prev.is_builtin() && !self.is_builtin {
                return Err(PortError::Validation("cannot unset builtin flag".into()));
            }
        }
        let id = match (self.id, existing) {
            (Some(raw), _) => AgentProfileId::new(raw).map_err(map_validation)?,
            (None, Some(prev)) => prev.id().clone(),
            (None, None) => {
                AgentProfileId::new(format!("profile:{}", slug.as_str())).map_err(map_validation)?
            }
        };
        let provider_id = AgentKindSlug::new(self.provider_id).map_err(map_agent_slug)?;
        let model_id = ModelId::new(self.model_id).map_err(map_validation)?;
        let reasoning_effort =
            ReasoningEffort::from_str_token(&self.reasoning_effort).map_err(map_validation)?;
        let permission_ceiling =
            PermissionCeiling::from_str_token(&self.permission_ceiling).map_err(map_validation)?;
        let mut stage_bindings = Vec::with_capacity(self.stage_bindings.len());
        for token in self.stage_bindings {
            stage_bindings.push(StageBinding::from_str_token(&token).map_err(map_validation)?);
        }
        let is_builtin = existing.map_or(self.is_builtin, |p| p.is_builtin() || self.is_builtin);
        let params = AgentProfileParams {
            id,
            slug,
            name: self.name,
            role: self.role,
            provider_id,
            model_id,
            reasoning_effort,
            permission_ceiling,
            stage_bindings,
            skill_ids: self.skill_ids,
            allowed_mcp_servers: self.allowed_mcp_servers,
            system_instructions: self.system_instructions,
            is_builtin,
        };
        AgentProfile::from_params(params).map_err(map_validation)
    }
}

fn map_validation(err: AgentProfileError) -> PortError {
    PortError::Validation(err.to_string())
}

fn map_agent_slug(err: AgentError) -> PortError {
    PortError::Validation(err.to_string())
}
