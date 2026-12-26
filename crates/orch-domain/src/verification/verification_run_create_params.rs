//! [`VerificationRunCreateParams`] for constructing runs.

use crate::board::{CardId, CardJourneyStep};

use super::gate_attempt::GateAttempt;
use super::gate_outcome::GateOutcome;
use super::verification_gate_id::VerificationGateId;
use super::verification_run_id::VerificationRunId;

/// Validated inputs for [`super::VerificationRun::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationRunCreateParams {
    /// Run id.
    pub run_id: VerificationRunId,
    /// Card id.
    pub card_id: CardId,
    /// Gate id.
    pub gate_id: VerificationGateId,
    /// Journey stage.
    pub stage: CardJourneyStep,
    /// Attempt rows.
    pub attempts: Vec<GateAttempt>,
    /// Final outcome.
    pub outcome: GateOutcome,
    /// Start Unix ms.
    pub started_at_unix_ms: i64,
    /// Finish Unix ms.
    pub finished_at_unix_ms: i64,
}
