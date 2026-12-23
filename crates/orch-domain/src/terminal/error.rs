//! Terminal bounded-context errors.

use thiserror::Error;

/// Errors from terminal value objects.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TerminalError {
    /// Session id failed validation.
    #[error("invalid terminal session id: {0}")]
    InvalidSessionId(String),
}
