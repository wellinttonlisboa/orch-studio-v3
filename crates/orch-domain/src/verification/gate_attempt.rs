//! [`GateAttempt`] single verification command try.

use super::error::VerificationError;
use super::gate_outcome::GateOutcome;

/// One bounded loop iteration against a gate command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateAttempt {
    attempt_number: u32,
    exit_code: i32,
    output_hash: String,
    summary_excerpt: String,
    duration_ms: i64,
    passed: bool,
    outcome: GateOutcome,
}

impl GateAttempt {
    /// Validates and constructs an attempt row.
    pub fn new(
        attempt_number: u32,
        exit_code: i32,
        output_hash: String,
        summary_excerpt: String,
        duration_ms: i64,
        passed: bool,
        outcome: GateOutcome,
    ) -> Result<Self, VerificationError> {
        if attempt_number < 1 {
            return Err(VerificationError::InvalidAttempt("attempt_number must be >= 1".into()));
        }
        if output_hash.len() > 128 {
            return Err(VerificationError::InvalidAttempt("output_hash too long".into()));
        }
        if summary_excerpt.len() > 4_096 {
            return Err(VerificationError::InvalidAttempt("summary_excerpt too long".into()));
        }
        if duration_ms < 0 {
            return Err(VerificationError::InvalidAttempt(
                "duration_ms must be non-negative".into(),
            ));
        }
        Ok(Self {
            attempt_number,
            exit_code,
            output_hash,
            summary_excerpt,
            duration_ms,
            passed,
            outcome,
        })
    }

    /// 1-based attempt index within the run.
    #[must_use]
    pub const fn attempt_number(&self) -> u32 {
        self.attempt_number
    }

    /// Process exit code, or `-1` when timed out.
    #[must_use]
    pub const fn exit_code(&self) -> i32 {
        self.exit_code
    }

    /// Hash fingerprint of captured output.
    #[must_use]
    pub fn output_hash(&self) -> &str {
        &self.output_hash
    }

    /// Short human-readable summary for timelines.
    #[must_use]
    pub fn summary_excerpt(&self) -> &str {
        &self.summary_excerpt
    }

    /// Wall-clock duration in milliseconds.
    #[must_use]
    pub const fn duration_ms(&self) -> i64 {
        self.duration_ms
    }

    /// Whether this attempt satisfied the gate command.
    #[must_use]
    pub const fn passed(&self) -> bool {
        self.passed
    }

    /// Named outcome assigned to this attempt.
    #[must_use]
    pub const fn outcome(&self) -> GateOutcome {
        self.outcome
    }
}
