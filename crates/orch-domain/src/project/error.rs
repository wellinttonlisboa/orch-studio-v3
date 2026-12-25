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

    /// Clone destination path failed validation.
    #[error("invalid workspace path: {0}")]
    InvalidWorkspacePath(String),

    /// GitHub repository reference failed validation.
    #[error("invalid github repository: {0}")]
    InvalidGitHubRepo(String),

    /// Unknown project kind slug.
    #[error("invalid project kind: {0}")]
    InvalidProjectKind(String),

    /// Unknown catalog health slug.
    #[error("invalid health status: {0}")]
    InvalidHealthStatus(String),

    /// Git policy section in `project.toml` failed validation.
    #[error("invalid git policy: {0}")]
    InvalidGitPolicy(String),
}
