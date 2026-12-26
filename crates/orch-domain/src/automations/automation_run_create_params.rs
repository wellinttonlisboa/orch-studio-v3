//! [`AutomationRunCreateParams`].

use super::automation_action_kind::AutomationActionKind;
use super::automation_run_id::AutomationRunId;
use super::automation_run_status::AutomationRunStatus;
use super::automation_source_kind::AutomationSourceKind;

/// Inputs to construct an [`super::automation_run::AutomationRun`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationRunCreateParams {
    pub id: AutomationRunId,
    pub source_kind: AutomationSourceKind,
    pub source_id: String,
    pub source_name: String,
    pub project_id: Option<String>,
    pub action_kind: AutomationActionKind,
    pub status: AutomationRunStatus,
    pub summary: String,
    pub duration_ms: u64,
    pub started_at_unix_ms: i64,
    pub finished_at_unix_ms: i64,
}
