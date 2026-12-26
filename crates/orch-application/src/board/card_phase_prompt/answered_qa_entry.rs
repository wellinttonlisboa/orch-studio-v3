//! One answered clarifying question included in phase prompts.

/// Prior Q&A pair supplied to the agent for context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnsweredQaEntry {
    question: String,
    answer: String,
}

impl AnsweredQaEntry {
    /// Creates an answered Q&A row.
    #[must_use]
    pub fn new(question: impl Into<String>, answer: impl Into<String>) -> Self {
        Self { question: question.into(), answer: answer.into() }
    }

    /// Question text.
    #[must_use]
    pub fn question(&self) -> &str {
        &self.question
    }

    /// User answer text.
    #[must_use]
    pub fn answer(&self) -> &str {
        &self.answer
    }
}
