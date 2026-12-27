//! Picks the profile that runs a stage.

use super::aggregate::AgentProfile;
use super::permission_ceiling::PermissionCeiling;
use crate::AgentKindSlug;
use crate::board::CardStage;

/// Among the profiles bound to `stage`, prefers one made for `provider`, if any, then one the user
/// created, then the least autonomous, then the first slug.
#[must_use]
pub fn select_stage_profile<'a>(
    profiles: impl IntoIterator<Item = &'a AgentProfile>,
    stage: CardStage,
    provider: Option<&AgentKindSlug>,
) -> Option<&'a AgentProfile> {
    profiles.into_iter().filter(|profile| profile.stage_bindings().contains(&stage)).min_by_key(
        |profile| {
            (
                provider.is_some_and(|wanted| profile.provider_id() != wanted),
                profile.is_builtin(),
                autonomy(profile.permission_ceiling()),
                profile.slug().clone(),
            )
        },
    )
}

/// Orders ceilings by what a run may do with nobody there to approve.
const fn autonomy(ceiling: PermissionCeiling) -> u8 {
    match ceiling {
        PermissionCeiling::ReadOnly => 0,
        PermissionCeiling::ApprovalRequired => 1,
        PermissionCeiling::WorkspaceWrite => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::select_stage_profile;
    use crate::{
        AgentKindSlug, AgentProfile, AgentProfileId, AgentProfileParams, AgentProfileSlug,
        CardStage, ModelId, PermissionCeiling, ReasoningEffort, builtin_agent_profiles,
    };

    fn custom(slug: &str, provider: &str) -> AgentProfile {
        AgentProfile::from_params(AgentProfileParams {
            id: AgentProfileId::new(slug).expect("id"),
            slug: AgentProfileSlug::new(slug).expect("slug"),
            name: slug.to_owned(),
            role: slug.to_owned(),
            provider_id: AgentKindSlug::new(provider).expect("provider"),
            model_id: ModelId::new("default").expect("model"),
            reasoning_effort: ReasoningEffort::Medium,
            permission_ceiling: PermissionCeiling::WorkspaceWrite,
            stage_bindings: vec![CardStage::Review],
            skill_ids: vec![],
            allowed_mcp_servers: vec![],
            system_instructions: None,
            is_builtin: false,
        })
        .expect("profile")
    }

    fn selected(extra: Vec<AgentProfile>, stage: CardStage, provider: &str) -> Option<String> {
        let mut profiles = builtin_agent_profiles().expect("builtins");
        profiles.extend(extra);
        let provider = AgentKindSlug::new(provider).expect("provider");
        select_stage_profile(&profiles, stage, Some(&provider))
            .map(|profile| profile.slug().as_str().to_owned())
    }

    #[test]
    fn review_goes_to_the_read_only_builtin() {
        let slug = selected(vec![], CardStage::Review, "claude_code");
        assert_eq!(slug.as_deref(), Some("reviewer"));
    }

    #[test]
    fn a_user_profile_wins_and_the_running_provider_wins_over_it() {
        let mine = || vec![custom("mine", "claude_code"), custom("mine-codex", "codex_cli")];
        let claude = selected(mine(), CardStage::Review, "claude_code");
        assert_eq!(claude.as_deref(), Some("mine"));
        let codex = selected(mine(), CardStage::Review, "codex_cli");
        assert_eq!(codex.as_deref(), Some("mine-codex"));
    }

    #[test]
    fn a_stage_nobody_covers_has_no_profile() {
        let provider = AgentKindSlug::new("claude_code").expect("provider");
        assert!(select_stage_profile(&[], CardStage::Implement, Some(&provider)).is_none());
    }
}
