//! Agent bounded-context errors.

use thiserror::Error;

/// Agent value-object and detection errors.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AgentError {
    /// Slug failed validation.
    #[error("request.invalid_id: {0}")]
    InvalidKindSlug(String),

    /// Empty agent label.
    #[error("request.invalid_name")]
    InvalidLabel(String),
}
