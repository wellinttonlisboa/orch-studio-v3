//! Query input.

/// Updates memory content and metadata.
pub struct UpdateMemoryQuery {
    /// Registered project id.
    pub project_id: String,
    /// Memory id slug.
    pub memory_id: String,
    /// Memory title.
    pub title: String,
    /// Memory body text.
    pub content: String,
    /// Memory tag labels.
    pub tags: Vec<String>,
    /// Memory source label.
    pub source: String,
    /// Memory kind token.
    pub kind: String,
}
