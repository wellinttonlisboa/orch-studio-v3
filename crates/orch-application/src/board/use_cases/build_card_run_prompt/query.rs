//! Query for building a card stage run prompt.

/// Builds the agent prompt for a card stage run.
pub struct BuildCardRunPromptQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Optional stage token; defaults to the card's current stage.
    pub stage: Option<String>,
}
