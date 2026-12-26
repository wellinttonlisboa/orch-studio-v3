//! List card verification runs query.

/// Filters for listing verification runs on a card.
pub struct ListCardVerificationRunsQuery {
    /// Owning project id token.
    pub project_id: String,
    /// Target card id token.
    pub card_id: String,
    /// Optional journey stage filter token.
    pub stage: Option<String>,
}
