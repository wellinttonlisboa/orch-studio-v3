//! Agent session validation errors.

use thiserror::Error;

/// Agent session domain errors.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AgentSessionError {
    /// Invalid session id token.
    #[error("request.invalid_id: {0}")]
    InvalidSessionId(String),
    /// Empty or invalid title.
    #[error("request.invalid_name")]
    InvalidTitle(String),
    /// Unknown or unsupported status token.
    #[error("request.invalid_value: {0}")]
    InvalidStatus(String),
    /// Unknown message role token.
    #[error("request.invalid_value: {0}")]
    InvalidMessageRole(String),
    /// Message body rejected.
    #[error("session.empty_message")]
    InvalidMessageContent,
    /// Illegal state transition.
    #[error("session.busy")]
    IllegalTransition,
    /// Invalid checkpoint id token.
    #[error("request.invalid_id: {0}")]
    InvalidCheckpointId(String),
    /// Invalid side chat id token.
    #[error("request.invalid_id: {0}")]
    InvalidSideChatId(String),
    /// Rewind operation rejected.
    #[error("session.rewind_refused")]
    RewindRejected(String),
}
