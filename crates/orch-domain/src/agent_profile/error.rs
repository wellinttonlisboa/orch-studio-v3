//! [`AgentProfileError`] for the agent profile bounded context.

use thiserror::Error;

/// Validation and invariant errors for agent profiles.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AgentProfileError {
    /// Invalid profile id token.
    #[error("invalid agent profile id: {0}")]
    InvalidId(String),
    /// Invalid kebab-case slug.
    #[error("invalid agent profile slug: {0}")]
    InvalidSlug(String),
    /// Invalid model id.
    #[error("invalid model id: {0}")]
    InvalidModelId(String),
    /// Unknown permission ceiling token.
    #[error("invalid permission ceiling: {0}")]
    InvalidPermissionCeiling(String),
    /// Unknown reasoning effort token.
    #[error("invalid reasoning effort: {0}")]
    InvalidReasoningEffort(String),
    /// Unknown workflow stage binding token.
    #[error("invalid stage binding: {0}")]
    InvalidStageBinding(String),
    /// Display name or role cannot be empty.
    #[error("invalid agent profile field: {0}")]
    InvalidField(String),
    /// Builtin profiles cannot be deleted or renamed in certain ways.
    #[error("builtin agent profile invariant: {0}")]
    BuiltinInvariant(String),
}
