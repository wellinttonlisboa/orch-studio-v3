//! Query for the constitution analyze gate.

/// Runs analyze on standard artifacts for a card.
pub struct AnalyzeCardSpecsQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}
