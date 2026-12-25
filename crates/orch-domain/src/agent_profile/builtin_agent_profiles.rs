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
use super::stage_binding::StageBinding;

use super::error::AgentProfileError;

fn map_agent_kind_err(err: AgentError) -> AgentProfileError {
    AgentProfileError::InvalidField(err.to_string())
}

fn builtin_profile(
    slug: &str,
    name: &str,
    role: &str,
    permission_ceiling: PermissionCeiling,
    stages: &[StageBinding],
    reasoning_effort: ReasoningEffort,
) -> Result<AgentProfile, AgentProfileError> {
    let slug_vo = AgentProfileSlug::new(slug)?;
    let id = AgentProfileId::new(format!("builtin:{slug}"))?;
    let provider = AgentKindSlug::new("claude_code").map_err(map_agent_kind_err)?;
    let model = ModelId::new("claude-sonnet-4-5")?;
    let params = AgentProfileParams {
        id,
        slug: slug_vo,
        name: name.to_owned(),
        role: role.to_owned(),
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
            "Specification refinement",
            PermissionCeiling::ReadOnly,
            &[StageBinding::Specify],
            ReasoningEffort::High,
        )?,
        builtin_profile(
            "architect",
            "Architect",
            "Architecture and task planning",
            PermissionCeiling::ReadOnly,
            &[StageBinding::Analysis, StageBinding::Tasks],
            ReasoningEffort::High,
        )?,
        builtin_profile(
            "implementer",
            "Implementer",
            "Implementation and prompts",
            PermissionCeiling::WorkspaceWrite,
            &[StageBinding::Prompts, StageBinding::Implement],
            ReasoningEffort::Medium,
        )?,
        builtin_profile(
            "qa",
            "QA",
            "Test design and review",
            PermissionCeiling::WorkspaceWrite,
            &[StageBinding::TestDesign, StageBinding::Review],
            ReasoningEffort::High,
        )?,
        builtin_profile(
            "reviewer",
            "Reviewer",
            "Review and verdict support",
            PermissionCeiling::ReadOnly,
            &[StageBinding::Review, StageBinding::Verdict],
            ReasoningEffort::High,
        )?,
        builtin_profile(
            "release-sre",
            "Release / SRE",
            "Controlled release operations",
            PermissionCeiling::ApprovalRequired,
            &[StageBinding::Release],
            ReasoningEffort::Medium,
        )?,
    ])
}
