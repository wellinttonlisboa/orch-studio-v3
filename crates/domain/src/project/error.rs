//! Project bounded-context errors.

use thiserror::Error;

/// Errors raised by project value objects and the [`super::Project`] aggregate.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ProjectError {
    /// Identifier failed validation.
    #[error("request.invalid_id: {0}")]
    InvalidProjectId(String),

    /// Workspace path failed validation.
    #[error("project.not_a_folder: {0}")]
    InvalidProjectPath(String),

    /// Display name failed validation.
    #[error("request.invalid_name")]
    InvalidDisplayName(String),

    /// Clone destination path failed validation.
    #[error("project.not_a_folder: {0}")]
    InvalidWorkspacePath(String),

    /// GitHub repository reference failed validation.
    #[error("project.invalid_github_repository: {0}")]
    InvalidGitHubRepo(String),

    /// The icon is not one that the app shows.
    #[error("project.invalid_icon: {0}")]
    InvalidIcon(String),

    /// The picture of the icon is too large.
    #[error("project.icon_too_large")]
    IconTooLarge,

    /// Unknown project kind slug.
    #[error("request.invalid_value: {0}")]
    InvalidProjectKind(String),

    /// Unknown catalog health slug.
    #[error("request.invalid_value: {0}")]
    InvalidHealthStatus(String),

    /// Git policy section in `project.toml` failed validation.
    #[error("project.invalid_git_policy")]
    InvalidGitPolicy(String),
}
