//! [`AutomationRun`] history row.

use super::automation_action_kind::AutomationActionKind;
use super::automation_error::AutomationError;
use super::automation_run_create_params::AutomationRunCreateParams;
use super::automation_run_id::AutomationRunId;
use super::automation_run_status::AutomationRunStatus;
use super::automation_source_kind::AutomationSourceKind;
use crate::journal::ActivityText;

/// Persisted automation execution entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationRun {
    id: AutomationRunId,
    source_kind: AutomationSourceKind,
    source_id: String,
    source_name: String,
    project_id: Option<String>,
    action_kind: AutomationActionKind,
    status: AutomationRunStatus,
    summary: ActivityText,
    duration_ms: u64,
    started_at_unix_ms: i64,
    finished_at_unix_ms: i64,
}

impl AutomationRun {
    /// Validates fields and constructs a run history row.
    pub fn new(params: AutomationRunCreateParams) -> Result<Self, AutomationError> {
        if params.source_id.trim().is_empty() || params.source_name.trim().is_empty() {
            return Err(AutomationError::InvalidField("source".into()));
        }
        if params.summary.to_string().len() > 4_096 {
            return Err(AutomationError::InvalidField("summary".into()));
        }
        Ok(Self {
            id: params.id,
            source_kind: params.source_kind,
            source_id: params.source_id,
            source_name: params.source_name,
            project_id: params.project_id,
            action_kind: params.action_kind,
            status: params.status,
            summary: params.summary,
            duration_ms: params.duration_ms,
            started_at_unix_ms: params.started_at_unix_ms,
            finished_at_unix_ms: params.finished_at_unix_ms,
        })
    }

    /// Stable run identifier.
    #[must_use]
    pub fn id(&self) -> &AutomationRunId {
        &self.id
    }

    /// Event trigger or scheduled routine origin.
    #[must_use]
    pub const fn source_kind(&self) -> AutomationSourceKind {
        self.source_kind
    }

    /// Id of the trigger or routine that started this run.
    #[must_use]
    pub fn source_id(&self) -> &str {
        &self.source_id
    }

    /// Display name of the automation source.
    #[must_use]
    pub fn source_name(&self) -> &str {
        &self.source_name
    }

    /// Optional project id when the action was project-scoped.
    #[must_use]
    pub fn project_id(&self) -> Option<&str> {
        self.project_id.as_deref()
    }

    /// Action kind that was executed.
    #[must_use]
    pub const fn action_kind(&self) -> AutomationActionKind {
        self.action_kind
    }

    /// Outcome status of the run.
    #[must_use]
    pub const fn status(&self) -> AutomationRunStatus {
        self.status
    }

    /// Redacted human-readable run summary.
    #[must_use]
    pub const fn summary(&self) -> &ActivityText {
        &self.summary
    }

    /// Elapsed wall-clock time in milliseconds.
    #[must_use]
    pub const fn duration_ms(&self) -> u64 {
        self.duration_ms
    }

    /// Epoch millis when the action started.
    #[must_use]
    pub const fn started_at_unix_ms(&self) -> i64 {
        self.started_at_unix_ms
    }

    /// Epoch millis when the action completed.
    #[must_use]
    pub const fn finished_at_unix_ms(&self) -> i64 {
        self.finished_at_unix_ms
    }
}
