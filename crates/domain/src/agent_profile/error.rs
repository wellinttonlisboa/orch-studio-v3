//! [`AgentProfileError`] for the agent profile bounded context.

use thiserror::Error;

/// Validation and invariant errors for agent profiles.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AgentProfileError {
    /// Invalid profile id token.
    #[error("request.invalid_id: {0}")]
    InvalidId(String),
    /// Invalid kebab-case slug.
    #[error("request.invalid_id: {0}")]
    InvalidSlug(String),
    /// Invalid model id.
    #[error("request.invalid_id: {0}")]
    InvalidModelId(String),
    /// Unknown permission ceiling token.
    #[error("request.invalid_value: {0}")]
    InvalidPermissionCeiling(String),
    /// Unknown reasoning effort token.
    #[error("request.invalid_value: {0}")]
    InvalidReasoningEffort(String),
    /// Unknown workflow stage binding token.
    #[error("request.invalid_value: {0}")]
    InvalidCardStage(String),
    /// Display name or role cannot be empty.
    #[error("agent_profile.invalid_{0}")]
    InvalidField(String),
    /// Builtin profiles cannot be deleted or renamed in certain ways.
    #[error("agent_profile.builtin_is_fixed")]
    BuiltinInvariant(String),
}
