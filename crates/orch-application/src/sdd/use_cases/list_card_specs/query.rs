//! Query for listing card spec artifacts.

/// Lists artifacts for one card.
pub struct ListCardSpecsQuery {
    /// Project id string.
    pub project_id: String,
    /// Card id string.
    pub card_id: String,
}
