//! Terminal bounded-context errors.

use thiserror::Error;

/// Errors from terminal value objects.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TerminalError {
    /// Session id failed validation.
    #[error("invalid terminal session id: {0}")]
    InvalidSessionId(String),
    /// Working directory failed validation.
    #[error("invalid shell working directory: {0}")]
    InvalidWorkingDirectory(String),
    /// CLI provider token failed validation.
    #[error("invalid cli provider")]
    InvalidCliProvider,
    /// Session title failed validation.
    #[error("invalid session title")]
    InvalidSessionTitle,
}
