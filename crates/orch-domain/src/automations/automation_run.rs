//! [`AutomationRun`] history row.

use super::automation_action_kind::AutomationActionKind;
use super::automation_run_create_params::AutomationRunCreateParams;
use super::automation_run_id::AutomationRunId;
use super::automation_run_status::AutomationRunStatus;
use super::automation_source_kind::AutomationSourceKind;
use super::error::AutomationError;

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
    summary: String,
    duration_ms: u64,
    started_at_unix_ms: i64,
    finished_at_unix_ms: i64,
}

impl AutomationRun {
    pub fn new(params: AutomationRunCreateParams) -> Result<Self, AutomationError> {
        if params.source_id.trim().is_empty() || params.source_name.trim().is_empty() {
            return Err(AutomationError::InvalidField("source".into()));
        }
        if params.summary.len() > 4_096 {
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

    #[must_use]
    pub fn id(&self) -> &AutomationRunId {
        &self.id
    }

    #[must_use]
    pub const fn source_kind(&self) -> AutomationSourceKind {
        self.source_kind
    }

    #[must_use]
    pub fn source_id(&self) -> &str {
        &self.source_id
    }

    #[must_use]
    pub fn source_name(&self) -> &str {
        &self.source_name
    }

    #[must_use]
    pub fn project_id(&self) -> Option<&str> {
        self.project_id.as_deref()
    }

    #[must_use]
    pub const fn action_kind(&self) -> AutomationActionKind {
        self.action_kind
    }

    #[must_use]
    pub const fn status(&self) -> AutomationRunStatus {
        self.status
    }

    #[must_use]
    pub fn summary(&self) -> &str {
        &self.summary
    }

    #[must_use]
    pub const fn duration_ms(&self) -> u64 {
        self.duration_ms
    }

    #[must_use]
    pub const fn started_at_unix_ms(&self) -> i64 {
        self.started_at_unix_ms
    }

    #[must_use]
    pub const fn finished_at_unix_ms(&self) -> i64 {
        self.finished_at_unix_ms
    }
}
