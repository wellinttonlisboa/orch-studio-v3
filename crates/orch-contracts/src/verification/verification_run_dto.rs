use orch_domain::VerificationRun;
use serde::{Deserialize, Serialize};
use specta::Type;

/// One row in a verification gate attempt timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct GateAttemptDto {
    /// One-based attempt index.
    pub attempt_number: u32,
    /// Shell exit code for the attempt.
    pub exit_code: i32,
    /// Hash of captured output for no-progress detection.
    pub output_hash: String,
    /// Short excerpt for the journal and UI.
    pub summary_excerpt: String,
    /// Command duration in milliseconds.
    pub duration_ms: i64,
    /// Whether the attempt satisfied pass criteria.
    pub passed: bool,
    /// Named outcome token (`passed`, `failed`, …).
    pub outcome: String,
}

/// Completed bounded verification run for a card and gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct VerificationRunDto {
    /// Run aggregate id.
    pub run_id: String,
    /// Card the gate was executed for.
    pub card_id: String,
    /// Gate configuration id.
    pub gate_id: String,
    /// Journey stage at execution time.
    pub stage: String,
    /// Ordered attempt history.
    pub attempts: Vec<GateAttemptDto>,
    /// Final loop outcome token.
    pub outcome: String,
    /// Run start timestamp (unix ms).
    pub started_at_unix_ms: i64,
    /// Run end timestamp (unix ms).
    pub finished_at_unix_ms: i64,
}

impl From<&VerificationRun> for VerificationRunDto {
    fn from(value: &VerificationRun) -> Self {
        Self {
            run_id: value.run_id().as_str().to_owned(),
            card_id: value.card_id().as_str().to_owned(),
            gate_id: value.gate_id().as_str().to_owned(),
            stage: value.stage().as_str().to_owned(),
            attempts: value
                .attempts()
                .iter()
                .map(|a| GateAttemptDto {
                    attempt_number: a.attempt_number(),
                    exit_code: a.exit_code(),
                    output_hash: a.output_hash().to_owned(),
                    summary_excerpt: a.summary_excerpt().to_owned(),
                    duration_ms: a.duration_ms(),
                    passed: a.passed(),
                    outcome: a.outcome().as_str().to_owned(),
                })
                .collect(),
            outcome: value.outcome().as_str().to_owned(),
            started_at_unix_ms: value.started_at_unix_ms(),
            finished_at_unix_ms: value.finished_at_unix_ms(),
        }
    }
}
