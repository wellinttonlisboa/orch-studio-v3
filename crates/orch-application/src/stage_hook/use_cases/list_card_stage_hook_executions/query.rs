//! List card stage hook executions query.

/// Filters for listing hook executions on a card.
pub struct ListCardStageHookExecutionsQuery {
    /// Owning project id token.
    pub project_id: String,
    /// Target card id token.
    pub card_id: String,
    /// Maximum rows to return.
    pub limit: u32,
}
