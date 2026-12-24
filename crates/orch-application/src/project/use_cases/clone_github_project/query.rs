//! [`CloneGitHubProjectQuery`] input.

/// Command to clone a GitHub repository and register it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneGitHubProjectQuery {
    /// Shorthand, HTTPS, or SSH GitHub repository reference.
    pub repo: String,
    /// Local directory that will become the workspace root.
    pub destination_dir: String,
    /// Optional display label override.
    pub display_name: Option<String>,
    /// Whether to bootstrap `.orch-v3/` and `AGENTS.md`.
    pub initialize_orch: bool,
}
