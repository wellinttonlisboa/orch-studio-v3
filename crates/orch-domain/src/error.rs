//! Typed domain errors.

use thiserror::Error;

/// Errors that originate in domain invariants and rules.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DomainError {
    /// A string field was empty when a non-empty value was required.
    #[error("value must not be empty: {field}")]
    EmptyValue {
        /// Name of the offending field.
        field: &'static str,
    },

    /// A path did not satisfy filesystem or project layout rules.
    #[error("invalid project path: {0}")]
    InvalidProjectPath(String),

    /// A card identifier was malformed.
    #[error("invalid card id: {0}")]
    InvalidCardId(String),

    /// A project identifier was malformed.
    #[error("invalid project id: {0}")]
    InvalidProjectId(String),

    /// Transition to the requested card status is not allowed.
    #[error("invalid card status transition from {from} to {to}")]
    InvalidCardStatusTransition {
        /// Current status.
        from: String,
        /// Requested status.
        to: String,
    },
}
