//! [`VerificationRun`] aggregate for a gate execution timeline.

use crate::board::{CardId, CardJourneyStep};

use super::error::VerificationError;
use super::gate_attempt::GateAttempt;
use super::gate_outcome::GateOutcome;
use super::verification_gate_id::VerificationGateId;
use super::verification_run_create_params::VerificationRunCreateParams;
use super::verification_run_id::VerificationRunId;

/// Persisted bounded verification loop for one card and gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationRun {
    run_id: VerificationRunId,
    card_id: CardId,
    gate_id: VerificationGateId,
    stage: CardJourneyStep,
    attempts: Vec<GateAttempt>,
    outcome: GateOutcome,
    started_at_unix_ms: i64,
    finished_at_unix_ms: i64,
}

impl VerificationRun {
    /// Constructs a run with validated timeline fields.
    pub fn new(params: VerificationRunCreateParams) -> Result<Self, VerificationError> {
        if params.started_at_unix_ms < 0 || params.finished_at_unix_ms < params.started_at_unix_ms {
            return Err(VerificationError::InvalidAttempt("invalid run timestamps".into()));
        }
        Ok(Self {
            run_id: params.run_id,
            card_id: params.card_id,
            gate_id: params.gate_id,
            stage: params.stage,
            attempts: params.attempts,
            outcome: params.outcome,
            started_at_unix_ms: params.started_at_unix_ms,
            finished_at_unix_ms: params.finished_at_unix_ms,
        })
    }

    /// Run id.
    #[must_use]
    pub fn run_id(&self) -> &VerificationRunId {
        &self.run_id
    }

    /// Card id.
    #[must_use]
    pub fn card_id(&self) -> &CardId {
        &self.card_id
    }

    /// Gate id.
    #[must_use]
    pub fn gate_id(&self) -> &VerificationGateId {
        &self.gate_id
    }

    /// Journey stage for this run.
    #[must_use]
    pub const fn stage(&self) -> CardJourneyStep {
        self.stage
    }

    /// Attempt timeline, oldest to newest.
    #[must_use]
    pub fn attempts(&self) -> &[GateAttempt] {
        &self.attempts
    }

    /// Final named outcome for the run.
    #[must_use]
    pub const fn outcome(&self) -> GateOutcome {
        self.outcome
    }

    /// Start timestamp (Unix ms).
    #[must_use]
    pub const fn started_at_unix_ms(&self) -> i64 {
        self.started_at_unix_ms
    }

    /// Finish timestamp (Unix ms).
    #[must_use]
    pub const fn finished_at_unix_ms(&self) -> i64 {
        self.finished_at_unix_ms
    }
}
