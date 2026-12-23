//! Query output for card quality summary.

use orch_domain::CardQualitySummary;

/// Card roll-up.
pub struct GetCardQualitySummaryOutput {
    /// Summary aggregate.
    pub summary: CardQualitySummary,
}
