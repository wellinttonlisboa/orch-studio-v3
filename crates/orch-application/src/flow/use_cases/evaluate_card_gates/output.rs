//! Handler output.

use orch_domain::GateEvaluation;

/// Gate evaluation result.
pub struct EvaluateCardGatesOutput {
    /// Domain gate evaluation aggregate.
    pub evaluation: GateEvaluation,
}
