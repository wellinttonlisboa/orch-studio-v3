//! Agent bounded-context errors.

use thiserror::Error;

/// Agent value-object and detection errors.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AgentError {
    /// Slug failed validation.
    #[error("invalid agent kind slug: {0}")]
    InvalidKindSlug(String),

    /// Empty agent label.
    #[error("invalid agent label: {0}")]
    InvalidLabel(String),
}
