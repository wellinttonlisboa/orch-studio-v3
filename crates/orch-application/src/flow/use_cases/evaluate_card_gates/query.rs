//! Query input.

/// Evaluates guardrails for a card gate.
pub struct EvaluateCardGatesQuery {
    /// Registered project id.
    pub project_id: String,
    /// Card undergoing the gate check.
    pub card_id: String,
    /// Flow gate token to evaluate.
    pub gate: String,
}
