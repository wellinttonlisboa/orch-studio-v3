//! Query for starting a phase agent run.

/// Starts an agent CLI run for the card's current or requested phase.
pub struct StartCardPhaseRunQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Optional phase token; defaults to card's current phase.
    pub phase: Option<String>,
    /// Agent provider slug.
    pub provider_slug: String,
    /// Optional prompt override.
    pub prompt: Option<String>,
}
