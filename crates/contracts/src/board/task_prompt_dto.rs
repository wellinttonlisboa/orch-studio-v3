//! What the agent is told about a task.

use application::board::use_cases::list_card_task_prompts::GuidedTaskPrompt;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Excerpt of a document that matters for a task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct TaskPromptPartDto {
    /// `task`, `requirements`, `approach`, or `done_when`.
    pub kind: String,
    /// Document it comes from.
    pub document: String,
    /// Where in the document.
    pub references: Vec<String>,
    /// The excerpt.
    pub text: String,
}

/// A task and what goes with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct TaskPromptDto {
    /// Such as `T004`.
    pub id: String,
    /// What to do.
    pub title: String,
    /// Phase it belongs to.
    pub phase: Option<String>,
    /// Whether it may be done along with others.
    pub parallel: bool,
    /// Whether it is done.
    pub checked: bool,
    /// Its line in `tasks.md`, from zero.
    pub line_index: u32,
    /// Excerpts of the documents.
    pub parts: Vec<TaskPromptPartDto>,
    /// What a person wrote for it.
    pub guidance: String,
}

/// Writes something for the agent to have in mind in a task.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct SaveTaskGuidanceBody {
    /// Blank for nothing.
    pub text: String,
}

impl From<GuidedTaskPrompt> for TaskPromptDto {
    fn from(own: GuidedTaskPrompt) -> Self {
        let parts = own.prompt.parts.into_iter().map(|part| TaskPromptPartDto {
            kind: part.kind.as_str().to_owned(),
            document: part.document.to_owned(),
            references: part.references,
            text: part.text,
        });
        Self {
            id: own.prompt.id,
            title: own.prompt.title,
            phase: own.prompt.phase,
            parallel: own.prompt.parallel,
            checked: own.prompt.checked,
            line_index: own.prompt.line_index,
            parts: parts.collect(),
            guidance: own.guidance,
        }
    }
}
