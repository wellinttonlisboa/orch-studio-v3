//! Input for reading a project file preview.

/// Query for a read-only file preview.
pub struct ReadProjectFileQuery {
    /// Registered project id.
    pub project_id: String,
    /// File path relative to the project root.
    pub relative_path: String,
}
