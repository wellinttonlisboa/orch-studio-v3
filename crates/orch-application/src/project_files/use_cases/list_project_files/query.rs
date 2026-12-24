//! Input for listing project files.

/// Query for one directory level in the project worktree.
pub struct ListProjectFilesQuery {
    /// Registered project id.
    pub project_id: String,
    /// Directory relative to project root (empty = root).
    pub root_relative: String,
    /// Optional case-insensitive substring filter on entry names.
    pub search: Option<String>,
}
