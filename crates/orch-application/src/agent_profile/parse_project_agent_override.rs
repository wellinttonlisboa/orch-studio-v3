//! Parses override command input.

use orch_domain::agent::AgentError;
use orch_domain::{
    AgentKindSlug, AgentProfileError, AgentProfileSlug, CardStage, ModelId, PermissionCeiling,
    ProjectAgentOverride, ReasoningEffort,
};

use crate::shared::ports::PortError;

/// Partial override fields from HTTP/Tauri adapters.
pub struct ProjectAgentOverrideInput {
    /// `slug` field.
    pub slug: String,
    /// Optional provider slug.
    pub provider_id: Option<String>,
    /// Optional model id.
    pub model_id: Option<String>,
    /// Optional reasoning effort token.
    pub reasoning_effort: Option<String>,
    /// Optional permission ceiling token.
    pub permission_ceiling: Option<String>,
    /// Optional stage binding tokens.
    pub stage_bindings: Option<Vec<String>>,
    /// Optional skill ids.
    pub skill_ids: Option<Vec<String>>,
    /// Optional MCP server allowlist.
    pub allowed_mcp_servers: Option<Vec<String>>,
    /// Optional system instructions.
    pub system_instructions: Option<String>,
}

impl ProjectAgentOverrideInput {
    /// Builds a domain override document.
    pub fn to_override(self) -> Result<ProjectAgentOverride, PortError> {
        let slug = AgentProfileSlug::new(self.slug).map_err(map_validation)?;
        let provider_id = optional_slug(self.provider_id)?;
        let model_id = optional_model(self.model_id)?;
        let reasoning_effort = optional_reasoning(self.reasoning_effort)?;
        let permission_ceiling = optional_ceiling(self.permission_ceiling)?;
        let stage_bindings = optional_stages(self.stage_bindings)?;
        Ok(ProjectAgentOverride {
            slug,
            provider_id,
            model_id,
            reasoning_effort,
            permission_ceiling,
            stage_bindings,
            skill_ids: self.skill_ids,
            allowed_mcp_servers: self.allowed_mcp_servers,
            system_instructions: self.system_instructions,
        })
    }
}

fn optional_slug(raw: Option<String>) -> Result<Option<AgentKindSlug>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => AgentKindSlug::new(value).map(Some).map_err(map_agent_slug),
    }
}

fn optional_model(raw: Option<String>) -> Result<Option<ModelId>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => ModelId::new(value).map(Some).map_err(map_validation),
    }
}

fn optional_reasoning(raw: Option<String>) -> Result<Option<ReasoningEffort>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => ReasoningEffort::from_str_token(&value).map(Some).map_err(map_validation),
    }
}

fn optional_ceiling(raw: Option<String>) -> Result<Option<PermissionCeiling>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => PermissionCeiling::from_str_token(&value).map(Some).map_err(map_validation),
    }
}

fn optional_stages(raw: Option<Vec<String>>) -> Result<Option<Vec<CardStage>>, PortError> {
    match raw {
        None => Ok(None),
        Some(tokens) if tokens.is_empty() => Ok(None),
        Some(tokens) => {
            let mut stages = Vec::with_capacity(tokens.len());
            for token in tokens {
                stages.push(
                    CardStage::from_work_token(&token)
                        .ok_or_else(|| PortError::Validation(format!("invalid stage: {token}")))?,
                );
            }
            Ok(Some(stages))
        }
    }
}

fn map_validation(err: AgentProfileError) -> PortError {
    PortError::Validation(err.to_string())
}

fn map_agent_slug(err: AgentError) -> PortError {
    PortError::Validation(err.to_string())
}
