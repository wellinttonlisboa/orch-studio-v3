//! Terminal bounded-context errors.

use thiserror::Error;

/// Errors from terminal value objects.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TerminalError {
    /// Session id failed validation.
    #[error("request.invalid_id: {0}")]
    InvalidSessionId(String),
    /// Working directory failed validation.
    #[error("project.not_a_folder: {0}")]
    InvalidWorkingDirectory(String),
    /// CLI provider token failed validation.
    #[error("agent.unknown_provider")]
    InvalidCliProvider,
    /// Session title failed validation.
    #[error("request.invalid_name")]
    InvalidSessionTitle,
}
