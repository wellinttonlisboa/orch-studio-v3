//! Project bounded-context errors.

use thiserror::Error;

/// Errors raised by project value objects and the [`super::Project`] aggregate.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ProjectError {
    /// Identifier failed validation.
    #[error("invalid project id: {0}")]
    InvalidProjectId(String),

    /// Workspace path failed validation.
    #[error("invalid project path: {0}")]
    InvalidProjectPath(String),

    /// Display name failed validation.
    #[error("invalid display name: {0}")]
    InvalidDisplayName(String),
}
