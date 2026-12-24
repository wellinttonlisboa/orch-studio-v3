//! Agent session validation errors.

use thiserror::Error;

/// Agent session domain errors.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AgentSessionError {
    /// Invalid session id token.
    #[error("invalid agent session id: {0}")]
    InvalidSessionId(String),
    /// Empty or invalid title.
    #[error("invalid session title: {0}")]
    InvalidTitle(String),
    /// Unknown or unsupported status token.
    #[error("invalid agent session status: {0}")]
    InvalidStatus(String),
    /// Unknown message role token.
    #[error("invalid agent session message role: {0}")]
    InvalidMessageRole(String),
    /// Message body rejected.
    #[error("invalid agent session message content")]
    InvalidMessageContent,
    /// Illegal state transition.
    #[error("illegal agent session transition")]
    IllegalTransition,
}
