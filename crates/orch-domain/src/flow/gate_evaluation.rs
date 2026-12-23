//! [`GateEvaluation`] aggregate result for a gate run.

use super::flow_gate::FlowGate;
use super::guardrail_check::GuardrailCheck;
use super::guardrail_verdict::GuardrailVerdict;
use crate::board::CardId;

/// Outcome of evaluating a [`FlowGate`] for one card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateEvaluation {
    gate: FlowGate,
    card_id: CardId,
    checks: Vec<GuardrailCheck>,
    allowed: bool,
}

impl GateEvaluation {
    /// Assembles evaluation from individual checks.
    #[must_use]
    pub fn from_checks(gate: FlowGate, card_id: CardId, checks: Vec<GuardrailCheck>) -> Self {
        let allowed = !checks.iter().any(|c| c.verdict().is_blocking());
        Self { gate, card_id, checks, allowed }
    }

    /// Gate that was evaluated.
    #[must_use]
    pub const fn gate(&self) -> FlowGate {
        self.gate
    }

    /// Target card.
    #[must_use]
    pub fn card_id(&self) -> &CardId {
        &self.card_id
    }

    /// Individual check results.
    #[must_use]
    pub fn checks(&self) -> &[GuardrailCheck] {
        &self.checks
    }

    /// Whether the transition may proceed without override.
    #[must_use]
    pub const fn allowed(&self) -> bool {
        self.allowed
    }

    /// Worst verdict across checks.
    #[must_use]
    pub fn overall_verdict(&self) -> GuardrailVerdict {
        if self.checks.iter().any(|c| c.verdict() == GuardrailVerdict::Block) {
            return GuardrailVerdict::Block;
        }
        if self.checks.iter().any(|c| c.verdict() == GuardrailVerdict::Warn) {
            return GuardrailVerdict::Warn;
        }
        GuardrailVerdict::Pass
    }
}
