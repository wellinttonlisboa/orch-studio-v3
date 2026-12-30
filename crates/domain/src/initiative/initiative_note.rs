//! [`InitiativeNote`].

/// One recorded fact of an initiative, with the instant it happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitiativeNote {
    at_unix_ms: u64,
    code: String,
    subject: String,
}

impl InitiativeNote {
    /// Records a fact. `code` is a stable activity key; `subject` names what it mentions.
    #[must_use]
    pub fn new(at_unix_ms: u64, code: impl Into<String>, subject: impl Into<String>) -> Self {
        Self { at_unix_ms, code: code.into(), subject: subject.into() }
    }

    /// When it happened.
    #[must_use]
    pub const fn at_unix_ms(&self) -> u64 {
        self.at_unix_ms
    }

    /// Activity code.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// What the code mentions.
    #[must_use]
    pub fn subject(&self) -> &str {
        &self.subject
    }
}
