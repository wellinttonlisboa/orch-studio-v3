//! Finds the agent of a stage.

use super::aggregate::AgentProfile;
use super::effective_agent_profile::EffectiveAgentProfile;
use super::effective_profile_source::EffectiveProfileSource;
use super::select_stage_profile::select_stage_profile;
use super::stage_agent::StageAgent;
use super::stage_agent_choice::StageAgentChoice;
use super::stage_agent_error::StageAgentError;
use super::stage_agent_origin::StageAgentOrigin;
use super::stage_agents::StageAgents;
use crate::AgentKindSlug;
use crate::board::CardStage;

/// CLI the profiles that come with the app are written with.
const SEED_PROVIDER: &str = "claude_code";

/// `once` changes one run only, then comes the pick of the project, then the one for every
/// project; each level fills what the one above left out. Without any, a profile made for the
/// stage is used.
pub fn resolve_stage_agent(
    stage: CardStage,
    once: &StageAgentChoice,
    project: &StageAgents,
    global: &StageAgents,
    profiles: &[EffectiveAgentProfile],
) -> Result<StageAgent, StageAgentError> {
    let nothing = StageAgentChoice::default();
    let (here, everywhere) = (project.choice(stage), global.choice(stage));
    let origin = match (here, everywhere) {
        (Some(_), _) => StageAgentOrigin::Project,
        (None, Some(_)) => StageAgentOrigin::Global,
        (None, None) => StageAgentOrigin::Automatic,
    };
    let picked = once.over(&here.unwrap_or(&nothing).over(everywhere.unwrap_or(&nothing)));
    let provider = picked.provider;
    let default_provider = project.default_provider().or_else(|| global.default_provider());

    let profile = if let Some(slug) = &picked.profile {
        Some(
            profiles
                .iter()
                .find(|effective| effective.profile().slug() == slug)
                .ok_or_else(|| StageAgentError::ProfileNotFound(slug.as_str().to_owned()))?,
        )
    } else {
        let preferred = provider.as_ref().or(default_provider);
        select_stage_profile(profiles.iter().map(EffectiveAgentProfile::profile), stage, preferred)
            .and_then(|found| profiles.iter().find(|item| item.profile() == found))
    };
    let provider = provider
        .or_else(|| profile.filter(|own| chose_its_provider(own)).map(provider_of))
        .or_else(|| default_provider.cloned())
        .or_else(|| profile.map(provider_of))
        .ok_or(StageAgentError::NoAgent)?;
    let profile: Option<AgentProfile> = profile.map(|effective| effective.profile().clone());
    Ok(StageAgent { profile, provider, origin })
}

fn provider_of(effective: &EffectiveAgentProfile) -> AgentKindSlug {
    effective.profile().provider_id().clone()
}

/// Whether a person decided the CLI of the profile, instead of it coming with the app.
fn chose_its_provider(effective: &EffectiveAgentProfile) -> bool {
    let profile = effective.profile();
    !profile.is_builtin()
        || effective.source() == EffectiveProfileSource::ProjectOverride
        || profile.provider_id().as_str() != SEED_PROVIDER
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::{AgentProfileId, AgentProfileParams, AgentProfileSlug, ModelId};
    use crate::{PermissionCeiling, ReasoningEffort, builtin_agent_profiles};

    const STAGE: CardStage = CardStage::Implement;

    fn cli(slug: &str) -> AgentKindSlug {
        AgentKindSlug::new(slug).expect("cli")
    }

    fn profiles() -> Vec<EffectiveAgentProfile> {
        let mine = AgentProfile::from_params(AgentProfileParams {
            id: AgentProfileId::new("mine").expect("id"),
            slug: AgentProfileSlug::new("mine").expect("slug"),
            name: "Mine".to_owned(),
            role: "Mine".to_owned(),
            provider_id: cli("gemini_cli"),
            model_id: ModelId::new("default").expect("model"),
            reasoning_effort: ReasoningEffort::Medium,
            permission_ceiling: PermissionCeiling::WorkspaceWrite,
            stage_bindings: vec![CardStage::Review],
            skill_ids: vec![],
            allowed_mcp_servers: vec![],
            system_instructions: None,
            is_builtin: false,
        })
        .expect("profile");
        let all = builtin_agent_profiles().expect("builtins").into_iter().chain([mine]);
        all.map(|own| EffectiveAgentProfile::from_global(&own, EffectiveProfileSource::Inherited))
            .collect()
    }

    fn pick(profile: Option<&str>, provider: Option<&str>) -> StageAgentChoice {
        StageAgentChoice {
            profile: profile.map(|slug| AgentProfileSlug::new(slug).expect("slug")),
            provider: provider.map(cli),
        }
    }

    fn agents(default: Option<&str>, choice: StageAgentChoice) -> StageAgents {
        StageAgents::new(default.map(cli), BTreeMap::from([(STAGE, choice)]))
    }

    fn resolved(
        once: StageAgentChoice,
        project: &StageAgents,
        global: &StageAgents,
    ) -> (String, String, StageAgentOrigin) {
        let agent = resolve_stage_agent(STAGE, &once, project, global, &profiles()).expect("agent");
        let profile = agent.profile.expect("profile").slug().as_str().to_owned();
        (profile, agent.provider.as_str().to_owned(), agent.origin)
    }

    fn expected(
        profile: &str,
        provider: &str,
        origin: StageAgentOrigin,
    ) -> (String, String, StageAgentOrigin) {
        (profile.to_owned(), provider.to_owned(), origin)
    }

    #[test]
    fn the_project_wins_over_every_project_and_both_over_the_automatic_one() {
        let none = StageAgents::default();
        let global = agents(None, pick(Some("mine"), None));
        let project = agents(None, pick(Some("architect"), Some("codex_cli")));
        let once = StageAgentChoice::default;
        assert_eq!(
            resolved(once(), &none, &none),
            expected("implementer", "claude_code", StageAgentOrigin::Automatic)
        );
        assert_eq!(
            resolved(once(), &none, &global),
            expected("mine", "gemini_cli", StageAgentOrigin::Global)
        );
        assert_eq!(
            resolved(once(), &project, &global),
            expected("architect", "codex_cli", StageAgentOrigin::Project)
        );
    }

    #[test]
    fn the_default_cli_runs_the_agents_of_the_app_but_not_those_made_for_another() {
        let none = StageAgents::default();
        let codex = agents(Some("codex_cli"), StageAgentChoice::default());
        let (profile, provider, _) = resolved(StageAgentChoice::default(), &none, &codex);
        assert_eq!((profile.as_str(), provider.as_str()), ("implementer", "codex_cli"));
        let mine = agents(Some("codex_cli"), pick(Some("mine"), None));
        assert_eq!(resolved(StageAgentChoice::default(), &mine, &none).1, "gemini_cli");
    }

    #[test]
    fn a_project_may_change_only_the_cli_of_the_agent_picked_everywhere() {
        let global = agents(None, pick(Some("mine"), None));
        let project = agents(None, pick(None, Some("codex_cli")));
        assert_eq!(
            resolved(StageAgentChoice::default(), &project, &global),
            expected("mine", "codex_cli", StageAgentOrigin::Project)
        );
    }

    #[test]
    fn one_run_may_change_the_cli_or_the_whole_agent() {
        let none = StageAgents::default();
        let project = agents(None, pick(Some("architect"), Some("codex_cli")));
        let (profile, provider, _) = resolved(pick(None, Some("cursor_cli")), &project, &none);
        assert_eq!((profile.as_str(), provider.as_str()), ("architect", "cursor_cli"));
        let (profile, provider, _) = resolved(pick(Some("mine"), None), &project, &none);
        assert_eq!((profile.as_str(), provider.as_str()), ("mine", "gemini_cli"));
    }

    #[test]
    fn a_deleted_agent_is_reported_instead_of_replaced() {
        let project = agents(None, pick(Some("gone"), None));
        let error = resolve_stage_agent(
            STAGE,
            &StageAgentChoice::default(),
            &project,
            &StageAgents::default(),
            &profiles(),
        );
        assert_eq!(error, Err(StageAgentError::ProfileNotFound("gone".to_owned())));
    }
}
