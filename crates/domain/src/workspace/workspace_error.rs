//! Workspace validation failures.

/// Errors raised by workspace value objects.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WorkspaceError {
    /// Workspace id is empty or has characters that are not allowed.
    #[error("workspace.invalid_id: {0}")]
    InvalidId(String),
    /// Display name is empty.
    #[error("workspace.invalid_name")]
    InvalidName,
    /// An initiative needs at least two member projects.
    #[error("workspace.too_few_projects")]
    TooFewProjects,
    /// A project id in the membership list is empty.
    #[error("workspace.invalid_project: {0}")]
    InvalidProject(String),
    /// The same project appears twice.
    #[error("workspace.duplicate_project: {0}")]
    DuplicateProject(String),
}
