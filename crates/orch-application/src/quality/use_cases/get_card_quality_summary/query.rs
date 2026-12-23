//! Query input for card quality summary.

/// Aggregates session metrics for a single card.
pub struct GetCardQualitySummaryQuery {
    /// Registered project id.
    pub project_id: String,
    /// Board card id.
    pub card_id: String,
}
