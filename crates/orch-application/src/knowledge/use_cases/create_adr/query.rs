//! Query input.

/// Creates an ADR for a project.
pub struct CreateAdrQuery {
    /// Registered project id.
    pub project_id: String,
    /// ADR title.
    pub title: String,
    /// ADR context section.
    pub context: String,
    /// ADR decision section.
    pub decision: String,
    /// ADR consequences section.
    pub consequences: String,
}
