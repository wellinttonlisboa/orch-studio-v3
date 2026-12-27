//! [`AutomationRunCreateParams`].

use super::automation_action_kind::AutomationActionKind;
use super::automation_run_id::AutomationRunId;
use super::automation_run_status::AutomationRunStatus;
use super::automation_source_kind::AutomationSourceKind;
use crate::journal::ActivityText;

/// Inputs to construct an [`super::automation_run::AutomationRun`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationRunCreateParams {
    /// Stable run identifier.
    pub id: AutomationRunId,
    /// Whether the run came from an event trigger or scheduled routine.
    pub source_kind: AutomationSourceKind,
    /// Trigger or routine id that initiated the run.
    pub source_id: String,
    /// Human-readable source label stored in history.
    pub source_name: String,
    /// Optional project scope for the action.
    pub project_id: Option<String>,
    /// Action executed for this run.
    pub action_kind: AutomationActionKind,
    /// Terminal outcome of the action.
    pub status: AutomationRunStatus,
    /// Redacted summary shown in UI and journal.
    pub summary: ActivityText,
    /// Wall-clock duration of the action in milliseconds.
    pub duration_ms: u64,
    /// Epoch millis when execution started.
    pub started_at_unix_ms: i64,
    /// Epoch millis when execution finished.
    pub finished_at_unix_ms: i64,
}
