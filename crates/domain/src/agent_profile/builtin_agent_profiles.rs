//! Built-in seed profiles for first-run catalog.

use crate::AgentKindSlug;
use crate::agent::AgentError;

use super::agent_profile_id::AgentProfileId;
use super::agent_profile_params::AgentProfileParams;
use super::agent_profile_slug::AgentProfileSlug;
use super::aggregate::AgentProfile;
use super::model_id::ModelId;
use super::permission_ceiling::PermissionCeiling;
use super::reasoning_effort::ReasoningEffort;
use crate::board::CardStage;

use super::error::AgentProfileError;

fn map_agent_kind_err(err: AgentError) -> AgentProfileError {
    AgentProfileError::InvalidField(err.to_string())
}

fn builtin_profile(
    slug: &str,
    name: &str,
    permission_ceiling: PermissionCeiling,
    stages: &[CardStage],
    reasoning_effort: ReasoningEffort,
) -> Result<AgentProfile, AgentProfileError> {
    let slug_vo = AgentProfileSlug::new(slug)?;
    let id = AgentProfileId::new(format!("builtin:{slug}"))?;
    let provider = AgentKindSlug::new("claude_code").map_err(map_agent_kind_err)?;
    let model = ModelId::new("sonnet")?;
    let params = AgentProfileParams {
        id,
        slug: slug_vo,
        name: name.to_owned(),
        role: String::new(),
        provider_id: provider,
        model_id: model,
        reasoning_effort,
        permission_ceiling,
        stage_bindings: stages.to_vec(),
        skill_ids: Vec::new(),
        allowed_mcp_servers: Vec::new(),
        system_instructions: None,
        is_builtin: true,
    };
    AgentProfile::from_params(params)
}

/// Six default global profiles.
pub fn builtin_agent_profiles() -> Result<Vec<AgentProfile>, AgentProfileError> {
    Ok(vec![
        builtin_profile(
            "refiner",
            "Refiner",
            PermissionCeiling::ReadOnly,
            &[CardStage::Specify],
            ReasoningEffort::High,
        )?,
        builtin_profile(
            "architect",
            "Architect",
            PermissionCeiling::ReadOnly,
            &[CardStage::Analysis, CardStage::Tasks],
            ReasoningEffort::High,
        )?,
        builtin_profile(
            "implementer",
            "Implementer",
            PermissionCeiling::WorkspaceWrite,
            &[CardStage::Prompts, CardStage::Implement],
            ReasoningEffort::Medium,
        )?,
        builtin_profile(
            "qa",
            "QA",
            PermissionCeiling::WorkspaceWrite,
            &[CardStage::TestDesign, CardStage::Review],
            ReasoningEffort::High,
        )?,
        builtin_profile(
            "reviewer",
            "Reviewer",
            PermissionCeiling::ReadOnly,
            &[CardStage::Review, CardStage::Verdict],
            ReasoningEffort::High,
        )?,
        builtin_profile(
            "release-sre",
            "Release / SRE",
            PermissionCeiling::ApprovalRequired,
            &[CardStage::Release],
            ReasoningEffort::Medium,
        )?,
    ])
}
