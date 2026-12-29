//! [`TaskPromptPart`].

/// What a part of the prompt of a task tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskPromptPartKind {
    /// The task itself.
    Task,
    /// What it answers to.
    Requirements,
    /// How the plan says to do it.
    Approach,
    /// How to know that it is done.
    DoneWhen,
}

impl TaskPromptPartKind {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Task => "task",
            Self::Requirements => "requirements",
            Self::Approach => "approach",
            Self::DoneWhen => "done_when",
        }
    }
}

/// Excerpt of a document that matters for a task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskPromptPart {
    /// What it tells.
    pub kind: TaskPromptPartKind,
    /// Document it comes from.
    pub document: &'static str,
    /// Where in the document: ids of requirements, or the title of a section.
    pub references: Vec<String>,
    /// The excerpt.
    pub text: String,
}
