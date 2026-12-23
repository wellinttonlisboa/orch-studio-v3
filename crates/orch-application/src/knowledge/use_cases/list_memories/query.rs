//! Query input.

/// Lists memories for a project.
pub struct ListMemoriesQuery {
    /// Registered project id.
    pub project_id: String,
    /// Optional filter by tag.
    pub tag: Option<String>,
}
