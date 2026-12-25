//! Merges a global [`AgentProfile`] with an optional [`ProjectAgentOverride`].

use super::agent_profile_params::AgentProfileParams;
use super::aggregate::AgentProfile;
use super::effective_agent_profile::EffectiveAgentProfile;
use super::effective_profile_source::EffectiveProfileSource;
use super::project_agent_override::ProjectAgentOverride;
use super::stage_binding::StageBinding;

/// Applies optional project overrides on top of a global profile.
#[must_use]
pub fn resolve_effective_agent_profile(
    global: &AgentProfile,
    project_override: Option<&ProjectAgentOverride>,
) -> EffectiveAgentProfile {
    let Some(override_doc) = project_override.filter(|doc| doc.has_overrides()) else {
        return EffectiveAgentProfile::from_global(global, EffectiveProfileSource::Inherited);
    };

    let stage_bindings: Vec<StageBinding> = match override_doc.stage_bindings() {
        Some(stages) if !stages.is_empty() => stages.to_vec(),
        _ => global.stage_bindings().to_vec(),
    };

    let params = AgentProfileParams {
        id: global.id().clone(),
        slug: global.slug().clone(),
        name: global.name().to_owned(),
        role: global.role().to_owned(),
        provider_id: override_doc
            .provider_id()
            .map_or_else(|| global.provider_id().clone(), Clone::clone),
        model_id: override_doc.model_id().map_or_else(|| global.model_id().clone(), Clone::clone),
        reasoning_effort: override_doc.reasoning_effort().unwrap_or(global.reasoning_effort()),
        permission_ceiling: override_doc
            .permission_ceiling()
            .unwrap_or(global.permission_ceiling()),
        stage_bindings,
        skill_ids: override_doc
            .skill_ids()
            .map_or_else(|| global.skill_ids().to_vec(), <[String]>::to_vec),
        allowed_mcp_servers: override_doc
            .allowed_mcp_servers()
            .map_or_else(|| global.allowed_mcp_servers().to_vec(), <[String]>::to_vec),
        system_instructions: override_doc
            .system_instructions()
            .map(ToOwned::to_owned)
            .or_else(|| global.system_instructions().map(ToOwned::to_owned)),
        is_builtin: global.is_builtin(),
    };

    AgentProfile::from_params(params).map_or_else(
        |_| EffectiveAgentProfile::from_global(global, EffectiveProfileSource::Inherited),
        |merged| {
            EffectiveAgentProfile::from_profile(merged, EffectiveProfileSource::ProjectOverride)
        },
    )
}
