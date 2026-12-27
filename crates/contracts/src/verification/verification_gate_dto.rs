use domain::VerificationGate;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Persisted verification gate definition for a project journey stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct VerificationGateDto {
    /// Stable gate id.
    pub id: String,
    /// Owning project id.
    pub project_id: String,
    /// Journey stage token.
    pub stage: String,
    /// Display name in the Quality UI.
    pub name: String,
    /// Shell command executed each attempt.
    pub command: String,
    /// Maximum verification attempts before cap stop.
    pub max_attempts: u32,
    /// Consecutive identical failure hashes that trigger no-progress stop.
    pub no_progress_window: u32,
    /// Per-attempt command timeout in seconds.
    pub timeout_secs: u64,
    /// When false, the gate is skipped by runners.
    pub enabled: bool,
    /// False while it waits for a person of this computer to let it run.
    pub confirmed: bool,
    /// When true, a failed final outcome blocks journey semantics.
    pub blocking: bool,
    /// Optional human rubric lines for review stages.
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
            confirmed: value.confirmed(),
            blocking: value.blocking(),
            rubric_criteria: value.rubric_criteria().to_vec(),
        }
    }
}

/// Upsert payload for a project verification gate.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UpsertVerificationGateBody {
    /// Stable gate id.
    pub id: String,
    /// Owning project id (must match URL path).
    pub project_id: String,
    /// Journey stage token.
    pub stage: String,
    /// Display name.
    pub name: String,
    /// Shell command.
    pub command: String,
    /// Maximum attempts.
    pub max_attempts: u32,
    /// No-progress window size.
    pub no_progress_window: u32,
    /// Per-attempt timeout seconds.
    pub timeout_secs: u64,
    /// Enabled flag.
    pub enabled: bool,
    /// Blocking flag.
    pub blocking: bool,
    /// Rubric criteria strings.
    pub rubric_criteria: Vec<String>,
}
