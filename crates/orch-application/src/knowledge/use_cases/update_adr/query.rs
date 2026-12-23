//! Query input.

/// Updates ADR content and optional status.
pub struct UpdateAdrQuery {
    /// Registered project id.
    pub project_id: String,
    /// ADR id slug.
    pub adr_id: String,
    /// ADR title.
    pub title: String,
    /// ADR context section.
    pub context: String,
    /// ADR decision section.
    pub decision: String,
    /// ADR consequences section.
    pub consequences: String,
    /// Optional status token.
    pub status: Option<String>,
}
