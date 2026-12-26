//! Infrastructure port failures.

use thiserror::Error;

/// Errors surfaced by outbound adapters.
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
    #[error("validation: {0}")]
    Validation(String),

    /// Missing project, skill, or other resource.
    #[error("not found: {0}")]
    NotFound(String),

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
