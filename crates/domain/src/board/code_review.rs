//! [`CodeReview`] — what an agent said after reading the changes.

/// Reading of the changes of a card by an agent, best another one than the one that wrote them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CodeReview {
    done: bool,
    summary: String,
}

impl CodeReview {
    /// A review that gave its findings, or only said something when `done` is false.
    #[must_use]
    pub fn new(done: bool, summary: impl Into<String>) -> Self {
        Self { done, summary: summary.into() }
    }

    /// Whether the findings are known.
    #[must_use]
    pub const fn done(&self) -> bool {
        self.done
    }

    /// Its conclusion, in the words of the agent.
    #[must_use]
    pub fn summary(&self) -> &str {
        &self.summary
    }
}
