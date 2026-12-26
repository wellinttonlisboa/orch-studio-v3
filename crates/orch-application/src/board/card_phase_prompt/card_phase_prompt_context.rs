//! Inputs for [`super::build_card_phase_prompt`].

use orch_domain::{Card, CardJourneyStep, CardPhase};

use super::answered_qa_entry::AnsweredQaEntry;
use super::card_phase_prompt_context_params::CardPhasePromptContextParams;

/// Loaded card, artifact snippets, and Q&A for prompt construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPhasePromptContext {
    card: Card,
    phase: CardPhase,
    journey_step: CardJourneyStep,
    constitution_md: Option<String>,
    spec_md: Option<String>,
    plan_md: Option<String>,
    tasks_md: Option<String>,
    phase_prompt_md: Option<String>,
    review_md: Option<String>,
    answered_qas: Vec<AnsweredQaEntry>,
}

impl CardPhasePromptContext {
    /// Creates prompt context from loaded project data.
    #[must_use]
    pub fn from_params(params: CardPhasePromptContextParams) -> Self {
        Self {
            card: params.card,
            phase: params.phase,
            journey_step: params.journey_step,
            constitution_md: params.constitution_md,
            spec_md: params.spec_md,
            plan_md: params.plan_md,
            tasks_md: params.tasks_md,
            phase_prompt_md: params.phase_prompt_md,
            review_md: params.review_md,
            answered_qas: params.answered_qas,
        }
    }

    /// Target card.
    #[must_use]
    pub fn card(&self) -> &Card {
        &self.card
    }

    /// Active delivery phase.
    #[must_use]
    pub const fn phase(&self) -> CardPhase {
        self.phase
    }

    /// Journey step derived from the card phase.
    #[must_use]
    pub const fn journey_step(&self) -> CardJourneyStep {
        self.journey_step
    }

    /// Optional `constitution.md` body.
    #[must_use]
    pub fn constitution_md(&self) -> Option<&str> {
        self.constitution_md.as_deref()
    }

    /// Optional existing `spec.md` body.
    #[must_use]
    pub fn spec_md(&self) -> Option<&str> {
        self.spec_md.as_deref()
    }

    /// Optional existing `plan.md` body.
    #[must_use]
    pub fn plan_md(&self) -> Option<&str> {
        self.plan_md.as_deref()
    }

    /// Optional existing `tasks.md` body.
    #[must_use]
    pub fn tasks_md(&self) -> Option<&str> {
        self.tasks_md.as_deref()
    }

    /// Optional `prompts/phase.md` body.
    #[must_use]
    pub fn phase_prompt_md(&self) -> Option<&str> {
        self.phase_prompt_md.as_deref()
    }

    /// Optional `review.md` body.
    #[must_use]
    pub fn review_md(&self) -> Option<&str> {
        self.review_md.as_deref()
    }

    /// Answered clarifying questions for this card.
    #[must_use]
    pub fn answered_qas(&self) -> &[AnsweredQaEntry] {
        &self.answered_qas
    }
}
