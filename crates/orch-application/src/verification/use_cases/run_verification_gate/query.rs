//! Run verification gate query.

/// Input for running one verification gate on a card.
pub struct RunVerificationGateQuery {
    /// Owning project id token.
    pub project_id: String,
    /// Target card id token.
    pub card_id: String,
    /// Gate id token to execute.
    pub gate_id: String,
}
