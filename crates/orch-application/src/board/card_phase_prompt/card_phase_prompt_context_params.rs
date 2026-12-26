//! Parameters for [`super::CardPhasePromptContext`].

use orch_domain::{Card, CardJourneyStep, CardPhase};

use super::answered_qa_entry::AnsweredQaEntry;

/// Loaded card metadata and artifact snippets for prompt building.
pub struct CardPhasePromptContextParams {
    /// Target card.
    pub card: Card,
    /// Active delivery phase.
    pub phase: CardPhase,
    /// Journey step for the phase.
    pub journey_step: CardJourneyStep,
    /// Optional `constitution.md` body.
    pub constitution_md: Option<String>,
    /// Optional `spec.md` body.
    pub spec_md: Option<String>,
    /// Optional `plan.md` body.
    pub plan_md: Option<String>,
    /// Optional `tasks.md` body.
    pub tasks_md: Option<String>,
    /// Optional `prompts/phase.md` body.
    pub phase_prompt_md: Option<String>,
    /// Optional `review.md` body.
    pub review_md: Option<String>,
    /// Answered clarifying questions.
    pub answered_qas: Vec<AnsweredQaEntry>,
}
