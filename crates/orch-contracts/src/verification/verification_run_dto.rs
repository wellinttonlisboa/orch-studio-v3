use orch_domain::VerificationRun;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct GateAttemptDto {
    pub attempt_number: u32,
    pub exit_code: i32,
    pub output_hash: String,
    pub summary_excerpt: String,
    pub duration_ms: i64,
    pub passed: bool,
    pub outcome: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct VerificationRunDto {
    pub run_id: String,
    pub card_id: String,
    pub gate_id: String,
    pub stage: String,
    pub attempts: Vec<GateAttemptDto>,
    pub outcome: String,
    pub started_at_unix_ms: i64,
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
