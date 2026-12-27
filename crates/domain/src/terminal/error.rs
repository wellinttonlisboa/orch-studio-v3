//! Terminal bounded-context errors.

use thiserror::Error;

/// Errors from terminal value objects.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TerminalError {
    /// Session id failed validation.
    #[error("request.invalid_id: {0}")]
    InvalidSessionId(String),
    /// CLI provider token failed validation.
    #[error("agent.unknown_provider")]
    InvalidCliProvider,
}
