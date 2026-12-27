//! Inputs for [`super::build_card_stage_prompt`].

use domain::{Card, CardStage, IssueComment};

use super::answered_qa_entry::AnsweredQaEntry;
use super::card_stage_prompt_context_params::CardStagePromptContextParams;

/// Loaded card, artifact snippets, and Q&A for prompt construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardStagePromptContext {
    card: Card,
    stage: CardStage,
    constitution_md: Option<String>,
    spec_md: Option<String>,
    plan_md: Option<String>,
    tasks_md: Option<String>,
    stage_prompt_md: Option<String>,
    review_md: Option<String>,
    answered_qas: Vec<AnsweredQaEntry>,
    issue_comments: Vec<IssueComment>,
}

impl CardStagePromptContext {
    /// Creates prompt context from loaded project data.
    #[must_use]
    pub fn from_params(params: CardStagePromptContextParams) -> Self {
        Self {
            card: params.card,
            stage: params.stage,
            constitution_md: params.constitution_md,
            spec_md: params.spec_md,
            plan_md: params.plan_md,
            tasks_md: params.tasks_md,
            stage_prompt_md: params.stage_prompt_md,
            review_md: params.review_md,
            answered_qas: params.answered_qas,
            issue_comments: params.issue_comments,
        }
    }

    /// Target card.
    #[must_use]
    pub fn card(&self) -> &Card {
        &self.card
    }

    /// Stage of the run.
    #[must_use]
    pub const fn stage(&self) -> CardStage {
        self.stage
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
    pub fn stage_prompt_md(&self) -> Option<&str> {
        self.stage_prompt_md.as_deref()
    }

    /// Optional `review.md` body.
    #[must_use]
    pub fn review_md(&self) -> Option<&str> {
        self.review_md.as_deref()
    }

    /// What people wrote in the issue of the card.
    #[must_use]
    pub fn issue_comments(&self) -> &[IssueComment] {
        &self.issue_comments
    }

    /// Answered clarifying questions for this card.
    #[must_use]
    pub fn answered_qas(&self) -> &[AnsweredQaEntry] {
        &self.answered_qas
    }
}
