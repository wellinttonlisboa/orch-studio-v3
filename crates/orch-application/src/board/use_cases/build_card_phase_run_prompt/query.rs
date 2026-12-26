//! Query for building a card phase run prompt.

/// Builds the agent prompt for a card phase run.
pub struct BuildCardPhaseRunPromptQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Optional phase token; defaults to the card's current phase.
    pub phase: Option<String>,
}
