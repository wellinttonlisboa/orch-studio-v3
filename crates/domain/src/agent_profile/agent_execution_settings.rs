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
/// Comes before the names of the skills.
const ON_DEMAND: &str = "These skills say how a kind of work is done here, and you cannot know \
     what they say from their names. Before you answer or change anything, look if one has to do \
     with your task, also when the task is small. If so, read its whole file first, and follow \
     it. Leave the others unread. The other files that a skill mentions are in the folder of its \
     file.";

/// What one agent execution may do and which model it uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentExecutionSettings {
    model: Option<ModelId>,
    reasoning_effort: Option<ReasoningEffort>,
    permission_ceiling: PermissionCeiling,
    system_instructions: Option<String>,
    skills: Vec<Skill>,
}

impl AgentExecutionSettings {
    /// Settings for an execution no profile covers: the provider's model and no autonomy beyond
    /// what the ceiling grants.
    #[must_use]
    pub const fn without_profile(permission_ceiling: PermissionCeiling) -> Self {
        Self {
            model: None,
            reasoning_effort: None,
            permission_ceiling,
            system_instructions: None,
            skills: Vec::new(),
        }
    }

    /// Settings for a conversation: the ceiling of the person, and the model and effort they picked.
    #[must_use]
    pub fn for_choice(
        permission_ceiling: PermissionCeiling,
        model: Option<ModelId>,
        effort: Option<ReasoningEffort>,
    ) -> Self {
        Self {
            model: model.filter(|own| !own.is_provider_default()),
            reasoning_effort: effort,
            permission_ceiling,
            system_instructions: None,
            skills: Vec::new(),
        }
    }

    /// Settings for a small question that needs no tool and no deep thinking.
    #[must_use]
    pub const fn small_question(model: Option<ModelId>, effort: Option<ReasoningEffort>) -> Self {
        Self {
            model,
            reasoning_effort: effort,
            permission_ceiling: PermissionCeiling::ReadOnly,
            system_instructions: None,
            skills: Vec::new(),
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
            skills: Vec::new(),
        }
    }

    /// The same agent, that only looks.
    #[must_use]
    pub fn read_only(self) -> Self {
        Self { permission_ceiling: PermissionCeiling::ReadOnly, ..self }
    }

    /// The same agent, with skills.
    #[must_use]
    pub fn with_skills(self, skills: Vec<Skill>) -> Self {
        Self { skills, ..self }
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

    /// Skills of the agent, in the order they were picked.
    #[must_use]
    pub fn skills(&self) -> &[Skill] {
        &self.skills
    }

    /// Instructions that come before the prompt, with every skill whole after them.
    pub fn instructions(&self) -> Result<Option<String>, SkillsTooLong> {
        self.instructions_with(self.skills.iter().map(whole).collect())
    }

    /// The same instructions for an agent that reads a skill only when it needs it, where it is.
    /// A skill that does not say when to use it goes whole.
    pub fn instructions_on_demand(&self) -> Result<Option<String>, SkillsTooLong> {
        let (mut told, mut named) = (Vec::new(), Vec::new());
        for skill in &self.skills {
            let about = skill.description().split_whitespace().collect::<Vec<_>>().join(" ");
            match skill.place().filter(|_| !about.is_empty()) {
                Some(place) => {
                    let (name, folder) = (skill.slug().as_str(), &place.folder);
                    named.push(format!("- {name}: {about}\n  File: {folder}/SKILL.md"));
                }
                None => told.push(whole(skill)),
            }
        }
        if !named.is_empty() {
            told.push(format!("<skills>\n{ON_DEMAND}\n\n{}\n</skills>", named.join("\n")));
        }
        self.instructions_with(told)
    }

    fn instructions_with(&self, skills: Vec<String>) -> Result<Option<String>, SkillsTooLong> {
        let skills = skills.join("\n\n");
        if skills.len() > MAX_SKILLS_BYTES {
            return Err(SkillsTooLong);
        }
        let skills = Some(skills).filter(|text| !text.is_empty());
        let parts: Vec<_> =
            [self.system_instructions.clone(), skills].into_iter().flatten().collect();
        Ok(Some(parts.join("\n\n")).filter(|text| !text.is_empty()))
    }
}

fn whole(skill: &Skill) -> String {
    skill.told(skill.body_markdown().trim())
}

#[cfg(test)]
mod tests {
    use super::AgentExecutionSettings;
    use crate::{
        AgentKindSlug, AgentProfile, ModelEntry, ModelId, PermissionCeiling, ProviderModelCatalog,
        ReasoningEffort, Skill, SkillOrigin, SkillPlace, SkillSlug, builtin_agent_profiles,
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

    fn skill(slug: &str, description: &str, body: &str) -> Skill {
        let slug = SkillSlug::new(slug).expect("slug");
        Skill::new(slug, "Name", description, body, vec![], 0).expect("skill")
    }

    #[test]
    fn whole_skills_come_after_the_instructions_or_not_at_all() {
        let with = |skills| AgentExecutionSettings {
            system_instructions: Some("Be brief.".to_owned()),
            skills,
            ..AgentExecutionSettings::without_profile(PermissionCeiling::ReadOnly)
        };
        let told = with(vec![skill("tests", "How to test", "Write them first.")]).instructions();
        let whole = "Be brief.\n\n<skill name=\"tests\">\nWrite them first.\n</skill>";
        assert_eq!(told, Ok(Some(whole.to_owned())));
        assert!(with(vec![skill("tests", "Long", &"x".repeat(70_000))]).instructions().is_err());
    }

    #[test]
    fn an_agent_that_reads_skills_gets_their_names_and_no_text() {
        let ceiling = PermissionCeiling::ReadOnly;
        let at = |skill: Skill, has_more| {
            let folder = format!("/skills/{}", skill.slug().as_str());
            skill.found_in(SkillOrigin::Agents, SkillPlace { folder, has_more })
        };
        let settings = AgentExecutionSettings::without_profile(ceiling).with_skills(vec![
            at(skill("long", "When\n  it is long", &"x".repeat(70_000)), true),
            at(skill("plain", " ", "No description."), true),
            at(skill("alone", " ", "Nothing else."), false),
        ]);
        let told = settings.instructions_on_demand().expect("fits").expect("told");
        assert!(told.contains("- long: When it is long\n  File: /skills/long/SKILL.md"), "{told}");
        let more =
            "No description.\n\nThe other files of this skill are in /skills/plain\n</skill>";
        assert!(told.contains(more), "{told}");
        assert!(!told.contains("xxx") && !told.contains("/skills/alone"), "{told}");
        let none = AgentExecutionSettings::without_profile(ceiling);
        assert_eq!(none.instructions_on_demand(), Ok(None));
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
