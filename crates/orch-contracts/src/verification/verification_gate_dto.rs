use orch_domain::VerificationGate;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct VerificationGateDto {
    pub id: String,
    pub project_id: String,
    pub stage: String,
    pub name: String,
    pub command: String,
    pub max_attempts: u32,
    pub no_progress_window: u32,
    pub timeout_secs: u64,
    pub enabled: bool,
    pub blocking: bool,
    pub rubric_criteria: Vec<String>,
}

impl From<&VerificationGate> for VerificationGateDto {
    fn from(value: &VerificationGate) -> Self {
        let limits = value.stop_limits();
        Self {
            id: value.id().as_str().to_owned(),
            project_id: value.project_id().as_str().to_owned(),
            stage: value.stage().as_str().to_owned(),
            name: value.name().to_owned(),
            command: value.command().to_owned(),
            max_attempts: limits.max_attempts(),
            no_progress_window: limits.no_progress_window(),
            timeout_secs: limits.timeout_secs(),
            enabled: value.enabled(),
            blocking: value.blocking(),
            rubric_criteria: value.rubric_criteria().to_vec(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UpsertVerificationGateBody {
    pub id: String,
    pub project_id: String,
    pub stage: String,
    pub name: String,
    pub command: String,
    pub max_attempts: u32,
    pub no_progress_window: u32,
    pub timeout_secs: u64,
    pub enabled: bool,
    pub blocking: bool,
    pub rubric_criteria: Vec<String>,
}
