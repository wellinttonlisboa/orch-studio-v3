//! Port failures.

use std::fmt;

use thiserror::Error;

use super::Reason;

/// Failures of use cases and outbound adapters.
///
/// [`Self::Validation`], [`Self::NotFound`], and [`Self::Refused`] reach people through a code of
/// the catalogs. The text of the others is a technical detail, in English, for the log.
#[derive(Debug, Error)]
pub enum PortError {
    /// I/O failure.
    #[error("io: {0}")]
    Io(String),

    /// Persistence / config failure.
    #[error("repository: {0}")]
    Repository(String),

    /// Agent probe failure.
    #[error("agent: {0}")]
    Agent(String),

    /// Request or domain rule violation.
    #[error("{0}")]
    Validation(Reason),

    /// Missing project, skill, or other resource.
    #[error("{0}")]
    NotFound(Reason),

    /// Git adapter failure.
    #[error("git: {0}")]
    Git(String),

    /// PTY / terminal adapter failure.
    #[error("terminal: {0}")]
    Terminal(String),

    /// Refusal the UI explains by itself: `code` names the message, `subject` fills it in.
    #[error("{code}: {subject}")]
    Refused {
        /// Stable, translatable code.
        code: &'static str,
        /// Name shown in the message.
        subject: String,
    },

    /// Missing or invalid authentication credentials.
    #[error("unauthorized: {0}")]
    Unauthorized(String),
}

impl PortError {
    /// A request that breaks a rule. `subject` is the name its message mentions, or empty.
    pub fn invalid(code: &'static str, subject: impl Into<String>) -> Self {
        Self::Validation(Reason::new(code, subject))
    }

    /// A request refused by the domain, or with content that cannot be read.
    pub fn rejected(error: impl fmt::Display) -> Self {
        Self::Validation(Reason::from_error(&error))
    }

    /// Content that cannot be read. `cause` is only for the log.
    pub fn unreadable(code: &'static str, cause: impl fmt::Display) -> Self {
        Self::Validation(Reason::new(code, "").with_detail(cause))
    }

    /// Something that does not exist. `subject` is the name its message mentions, or empty.
    pub fn missing(code: &'static str, subject: impl Into<String>) -> Self {
        Self::NotFound(Reason::new(code, subject))
    }

    /// Code and subject of the message for people.
    #[must_use]
    pub fn message(&self) -> (&str, &str) {
        match self {
            Self::Validation(reason) | Self::NotFound(reason) => (reason.code(), reason.subject()),
            Self::Refused { code, subject } => (code, subject),
            // What git answered is the only explanation there is.
            Self::Git(output) => ("internal.git", output),
            Self::Io(_) => ("internal.files", ""),
            Self::Repository(_) => ("internal.storage", ""),
            Self::Agent(_) => ("internal.agent", ""),
            Self::Terminal(_) => ("internal.terminal", ""),
            Self::Unauthorized(_) => ("api_access.invalid_credential", ""),
        }
    }
}
