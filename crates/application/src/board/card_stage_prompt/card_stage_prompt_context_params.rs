//! Parameters for [`super::CardStagePromptContext`].

use domain::{Card, CardStage, IssueComment};

use super::answered_qa_entry::AnsweredQaEntry;

/// Loaded card metadata and artifact snippets for prompt building.
pub struct CardStagePromptContextParams {
    /// Target card.
    pub card: Card,
    /// Stage of the run.
    pub stage: CardStage,
    /// Optional `constitution.md` body.
    pub constitution_md: Option<String>,
    /// Optional `spec.md` body.
    pub spec_md: Option<String>,
    /// Optional `plan.md` body.
    pub plan_md: Option<String>,
    /// Optional `tasks.md` body.
    pub tasks_md: Option<String>,
    /// Optional `prompts/phase.md` body.
    pub stage_prompt_md: Option<String>,
    /// Optional `review.md` body.
    pub review_md: Option<String>,
    /// Answered clarifying questions.
    pub answered_qas: Vec<AnsweredQaEntry>,
    /// What people wrote in the issue of the card.
    pub issue_comments: Vec<IssueComment>,
}
