//! Parses wire tokens into domain agent profile fields.

use orch_domain::agent::AgentError;
use orch_domain::{
    AgentKindSlug, AgentProfile, AgentProfileError, AgentProfileId, AgentProfileParams,
    AgentProfileSlug, CardStage, ModelId, PermissionCeiling, ReasoningEffort,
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
        if let Some(prev) = existing
            && prev.slug() != &slug
        {
            return Err(PortError::Validation("slug cannot change".into()));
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
            stage_bindings.push(
                CardStage::from_work_token(&token)
                    .ok_or_else(|| PortError::Validation(format!("invalid stage: {token}")))?,
            );
        }
        let is_builtin = existing.map_or(self.is_builtin, AgentProfile::is_builtin);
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

#[cfg(test)]
mod tests {
    use orch_domain::builtin_agent_profiles;

    use super::*;

    #[test]
    fn update_builtin_ignores_wire_builtin_false() {
        let globals = builtin_agent_profiles().expect("builtins");
        let existing = globals.iter().find(|p| p.slug().as_str() == "refiner").expect("refiner");
        let input = AgentProfileFieldInput {
            id: None,
            slug: existing.slug().as_str().to_owned(),
            name: "Refiner touched".into(),
            role: existing.role().to_owned(),
            provider_id: existing.provider_id().as_str().to_owned(),
            model_id: existing.model_id().as_str().to_owned(),
            reasoning_effort: existing.reasoning_effort().as_str().to_owned(),
            permission_ceiling: existing.permission_ceiling().as_str().to_owned(),
            stage_bindings: existing
                .stage_bindings()
                .iter()
                .map(|s| s.as_str().to_owned())
                .collect(),
            skill_ids: existing.skill_ids().to_vec(),
            allowed_mcp_servers: existing.allowed_mcp_servers().to_vec(),
            system_instructions: existing.system_instructions().map(ToOwned::to_owned),
            is_builtin: false,
        };
        let updated = input.to_profile(Some(existing)).expect("update");
        assert!(updated.is_builtin());
        assert_eq!(updated.name(), "Refiner touched");
    }
}
