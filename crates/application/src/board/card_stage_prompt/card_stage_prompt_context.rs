//! Inputs for [`super::build_card_stage_prompt`].

use domain::{Card, CardStage, IssueComment, SpecCheck, TaskPrompt};

use super::answered_qa_entry::AnsweredQaEntry;
use super::prompt_document::PromptDocument;
use super::task_guidance::TaskGuidance;

/// The card, its documents, and what people said about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardStagePromptContext {
    /// Target card.
    pub card: Card,
    /// Stage of the run.
    pub stage: CardStage,
    /// The check, when the run only looks at what was done.
    pub check: Option<SpecCheck>,
    /// Principles of the project.
    pub constitution: Option<String>,
    /// Documents of the card that matter in this stage.
    pub documents: Vec<PromptDocument>,
    /// Answered questions.
    pub answered_qas: Vec<AnsweredQaEntry>,
    /// What people wrote in the issue of the card.
    pub issue_comments: Vec<IssueComment>,
    /// What a person wrote for the open tasks.
    pub guidance: Vec<TaskGuidance>,
    /// The only tasks of this run. Empty for all the open ones.
    pub only: Vec<TaskPrompt>,
    /// Commit where the branch of the card began, for a review.
    pub base: Option<String>,
}
