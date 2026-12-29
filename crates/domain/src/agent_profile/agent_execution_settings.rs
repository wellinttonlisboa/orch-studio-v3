//! [`AgentExecutionSettings`].

use super::aggregate::AgentProfile;
use super::model_id::ModelId;
use super::permission_ceiling::PermissionCeiling;
use super::provider_model_catalog::ProviderModelCatalog;
use super::reasoning_effort::ReasoningEffort;
use super::skills_too_long::SkillsTooLong;
use crate::skills::Skill;

/// Some CLIs take the instructions as an argument, and Linux caps one at 128 KiB.
const MAX_SKILLS_BYTES: usize = 60_000;

/// What one agent execution may do and which model it uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentExecutionSettings {
    model: Option<ModelId>,
    reasoning_effort: Option<ReasoningEffort>,
    permission_ceiling: PermissionCeiling,
    system_instructions: Option<String>,
}

impl AgentExecutionSettings {
    /// Settings for an execution no profile covers: the provider's model and no autonomy beyond
    /// what the ceiling grants.
    #[must_use]
    pub const fn without_profile(permission_ceiling: PermissionCeiling) -> Self {
        Self { model: None, reasoning_effort: None, permission_ceiling, system_instructions: None }
    }

    /// Settings for a small question that needs no tool and no deep thinking.
    #[must_use]
    pub const fn small_question(model: Option<ModelId>, effort: Option<ReasoningEffort>) -> Self {
        Self {
            model,
            reasoning_effort: effort,
            permission_ceiling: PermissionCeiling::ReadOnly,
            system_instructions: None,
        }
    }

    /// Applies a profile to the provider that will run it.
    ///
    /// Ceiling and instructions always hold. Model and effort belong to one provider, so they
    /// hold only when `catalog`, the catalog of the running provider, still offers them.
    #[must_use]
    pub fn for_profile(profile: &AgentProfile, catalog: Option<&ProviderModelCatalog>) -> Self {
        let entry = catalog
            .filter(|catalog| catalog.provider_id() == profile.provider_id())
            .and_then(|catalog| catalog.model(profile.model_id()));
        Self {
            model: entry
                .map(|entry| entry.model_id().clone())
                .filter(|model| !model.is_provider_default()),
            reasoning_effort: entry
                .filter(|entry| {
                    entry.supported_reasoning_efforts().contains(&profile.reasoning_effort())
                })
                .map(|_| profile.reasoning_effort()),
            permission_ceiling: profile.permission_ceiling(),
            system_instructions: profile
                .system_instructions()
                .filter(|text| !text.trim().is_empty())
                .map(str::to_owned),
        }
    }

    /// The same agent, that only looks.
    #[must_use]
    pub fn read_only(self) -> Self {
        Self { permission_ceiling: PermissionCeiling::ReadOnly, ..self }
    }

    /// Adds the skills of the agent, whole, after its instructions.
    pub fn with_skills(mut self, skills: &[Skill]) -> Result<Self, SkillsTooLong> {
        if skills.is_empty() {
            return Ok(self);
        }
        let told = skills.iter().map(|skill| {
            let (name, body) = (skill.slug().as_str(), skill.body_markdown().trim());
            format!("<skill name=\"{name}\">\n{body}\n</skill>")
        });
        let told = told.collect::<Vec<_>>().join("\n\n");
        if told.len() > MAX_SKILLS_BYTES {
            return Err(SkillsTooLong);
        }
        let parts = [self.system_instructions.take(), Some(told)];
        self.system_instructions =
            Some(parts.into_iter().flatten().collect::<Vec<_>>().join("\n\n"));
        Ok(self)
    }

    /// Model to request; `None` leaves the choice to the provider.
    #[must_use]
    pub const fn model(&self) -> Option<&ModelId> {
        self.model.as_ref()
    }

    /// Reasoning depth to request; `None` leaves the choice to the provider.
    #[must_use]
    pub const fn reasoning_effort(&self) -> Option<ReasoningEffort> {
        self.reasoning_effort
    }

    /// Autonomy the execution must not exceed.
    #[must_use]
    pub const fn permission_ceiling(&self) -> PermissionCeiling {
        self.permission_ceiling
    }

    /// Instructions that come before the prompt.
    #[must_use]
    pub fn system_instructions(&self) -> Option<&str> {
        self.system_instructions.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::AgentExecutionSettings;
    use crate::{
        AgentKindSlug, AgentProfile, ModelEntry, ModelId, PermissionCeiling, ProviderModelCatalog,
        ReasoningEffort, Skill, SkillSlug, builtin_agent_profiles,
    };

    fn implementer() -> AgentProfile {
        builtin_agent_profiles()
            .expect("builtins")
            .into_iter()
            .find(|profile| profile.slug().as_str() == "implementer")
            .expect("implementer")
    }

    fn catalog(provider: &str, model: &str, efforts: Vec<ReasoningEffort>) -> ProviderModelCatalog {
        let model = ModelEntry::new(ModelId::new(model).expect("model"), model, efforts);
        ProviderModelCatalog::new(
            AgentKindSlug::new(provider).expect("slug"),
            provider,
            vec![model],
        )
    }

    #[test]
    fn model_and_effort_reach_the_provider_that_offers_them() {
        let catalog = catalog("claude_code", "sonnet", vec![ReasoningEffort::Medium]);
        let settings = AgentExecutionSettings::for_profile(&implementer(), Some(&catalog));
        assert_eq!(settings.model().map(ModelId::as_str), Some("sonnet"));
        assert_eq!(settings.reasoning_effort(), Some(ReasoningEffort::Medium));
    }

    #[test]
    fn skills_come_after_the_instructions_or_not_at_all() {
        let skill = |body: &str| {
            let slug = SkillSlug::new("tests").expect("slug");
            Skill::new(slug, "Tests", "", body, vec![], 0).expect("skill")
        };
        let settings = || AgentExecutionSettings::for_profile(&implementer(), None);
        let own = settings().system_instructions().unwrap_or_default().to_owned();
        let with = settings().with_skills(&[skill("Write them first.")]).expect("fits");
        let told = with.system_instructions().expect("told");
        assert!(told.starts_with(&own));
        assert!(told.ends_with("<skill name=\"tests\">\nWrite them first.\n</skill>"));
        assert!(settings().with_skills(&[skill(&"x".repeat(70_000))]).is_err());
        assert_eq!(settings().with_skills(&[]), Ok(settings()));
    }

    #[test]
    fn another_provider_or_a_retired_model_keeps_only_the_ceiling() {
        let other = catalog("codex_cli", "sonnet", vec![ReasoningEffort::Medium]);
        let retired = catalog("claude_code", "opus", vec![ReasoningEffort::Medium]);
        for catalog in [Some(&other), Some(&retired), None] {
            let settings = AgentExecutionSettings::for_profile(&implementer(), catalog);
            assert_eq!(settings.model(), None);
            assert_eq!(settings.reasoning_effort(), None);
            assert_eq!(settings.permission_ceiling(), PermissionCeiling::WorkspaceWrite);
        }
    }
}
