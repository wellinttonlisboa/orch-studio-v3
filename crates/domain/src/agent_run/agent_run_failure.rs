//! [`AgentRunFailure`].

/// Why a run failed, for the screen to say in the language of the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRunFailure {
    /// Stable, translatable code.
    pub code: String,
    /// Name or number that the message mentions, or empty.
    pub subject: String,
}

impl AgentRunFailure {
    /// A failure from its code.
    #[must_use]
    pub fn new(code: &str, subject: impl Into<String>) -> Self {
        Self { code: code.to_owned(), subject: subject.into() }
    }
}
