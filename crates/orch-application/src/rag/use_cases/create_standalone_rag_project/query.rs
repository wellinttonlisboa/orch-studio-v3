//! Query input.

/// Creates a new directory, bootstraps Orch, enables RAG, and registers the project.
pub struct CreateStandaloneRagProjectQuery {
    /// Parent directory containing the new folder.
    pub parent_path: String,
    /// New folder name (also used as display name when `display_name` is absent).
    pub folder_name: String,
    /// Optional display name override.
    pub display_name: Option<String>,
    /// Whether to run git init during bootstrap.
    pub init_git: bool,
}
