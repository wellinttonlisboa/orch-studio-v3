//! HTTP representation of one automation run history row.

use domain::AutomationRun;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::journal::ActivityTextDto;

/// Persisted automation execution record returned by the API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AutomationRunDto {
    /// Stable run identifier.
    pub id: String,
    /// `event` or `routine` source kind token.
    pub source_kind: String,
    /// Trigger or routine id that started the run.
    pub source_id: String,
    /// Human-readable automation source name.
    pub source_name: String,
    /// Optional project scope for the action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Action kind token (for example `run_doctor`).
    pub action_kind: String,
    /// Outcome status token.
    pub status: String,
    /// Redacted summary shown in UI and journal.
    pub summary: ActivityTextDto,
    /// Wall-clock duration in milliseconds.
    #[specta(type = f64)]
    pub duration_ms: u64,
    /// Epoch millis when execution started.
    #[specta(type = f64)]
    pub started_at_unix_ms: i64,
    /// Epoch millis when execution finished.
    #[specta(type = f64)]
    pub finished_at_unix_ms: i64,
}

impl From<&AutomationRun> for AutomationRunDto {
    fn from(value: &AutomationRun) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            source_kind: value.source_kind().as_str().to_owned(),
            source_id: value.source_id().to_owned(),
            source_name: value.source_name().to_owned(),
            project_id: value.project_id().map(str::to_owned),
            action_kind: value.action_kind().as_str().to_owned(),
            status: value.status().as_str().to_owned(),
            summary: value.summary().into(),
            duration_ms: value.duration_ms(),
            started_at_unix_ms: value.started_at_unix_ms(),
            finished_at_unix_ms: value.finished_at_unix_ms(),
        }
    }
}
