//! [`StageAgents`].

use std::collections::BTreeMap;

use super::stage_agent_choice::StageAgentChoice;
use crate::AgentKindSlug;
use crate::board::CardStage;

/// Agents picked for the stages of a project, or of every project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StageAgents {
    default_provider: Option<AgentKindSlug>,
    choices: BTreeMap<CardStage, StageAgentChoice>,
}

impl StageAgents {
    /// Keeps the stages somebody picked something for.
    #[must_use]
    pub fn new(
        default_provider: Option<AgentKindSlug>,
        choices: BTreeMap<CardStage, StageAgentChoice>,
    ) -> Self {
        let choices = choices.into_iter().filter(|(_, choice)| !choice.is_empty()).collect();
        Self { default_provider, choices }
    }

    /// CLI for the profiles that come with the app, which are not made for one in particular.
    #[must_use]
    pub const fn default_provider(&self) -> Option<&AgentKindSlug> {
        self.default_provider.as_ref()
    }

    /// Picks by stage.
    #[must_use]
    pub const fn choices(&self) -> &BTreeMap<CardStage, StageAgentChoice> {
        &self.choices
    }

    /// Pick of one stage.
    #[must_use]
    pub fn choice(&self, stage: CardStage) -> Option<&StageAgentChoice> {
        self.choices.get(&stage)
    }
}
