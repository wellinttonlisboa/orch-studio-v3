//! [`InitializeProjectQuery`].

/// Registers a workspace after writing starter files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitializeProjectQuery {
    /// Workspace root path.
    pub path: String,
    /// Optional display name.
    pub display_name: Option<String>,
    /// Run `git init` when not already a repository.
    pub init_git: bool,
}
