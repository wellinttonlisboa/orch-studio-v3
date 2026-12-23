//! Query input.

/// Evaluates guardrails for a card gate.
pub struct EvaluateCardGatesQuery {
    pub project_id: String,
    pub card_id: String,
    pub gate: String,
}
