//! [`TaskPrompt`].

use super::task_prompt_part::TaskPromptPart;

/// What the agent is told about one task, taken from the documents of the card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskPrompt {
    /// Id written in the task, such as `T004`, or its place in the file.
    pub id: String,
    /// What to do, without the marks.
    pub title: String,
    /// Phase of the task in `tasks.md`.
    pub phase: Option<String>,
    /// Whether it may be done along with others.
    pub parallel: bool,
    /// Whether it is done.
    pub checked: bool,
    /// Line of the task in `tasks.md`, from zero.
    pub line_index: u32,
    /// Excerpts of the documents.
    pub parts: Vec<TaskPromptPart>,
}

impl TaskPrompt {
    /// Where the guidance of a person for this task is kept, beside the documents of the card.
    #[must_use]
    pub fn guidance_path(&self) -> String {
        guidance_path_of(&self.id)
    }
}

/// Path of the guidance for the task `id`.
#[must_use]
pub fn guidance_path_of(id: &str) -> String {
    format!("prompts/{id}.md")
}
