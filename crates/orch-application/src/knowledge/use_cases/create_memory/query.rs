//! Query input.

/// Creates a memory for a project.
pub struct CreateMemoryQuery {
    /// Registered project id.
    pub project_id: String,
    /// Memory title.
    pub title: String,
    /// Memory body text.
    pub content: String,
    /// Memory source label.
    pub source: String,
    /// Memory kind token.
    pub kind: String,
    /// Memory tag labels.
    pub tags: Vec<String>,
}
