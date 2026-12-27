//! [`ScheduledRoutine`] aggregate.

use super::automation_action_kind::AutomationActionKind;
use super::automation_error::AutomationError;
use super::cron_expression::CronExpression;
use super::scheduled_routine_create_params::ScheduledRoutineCreateParams;
use super::scheduled_routine_id::ScheduledRoutineId;

/// Time-based automation (global or project scope).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledRoutine {
    id: ScheduledRoutineId,
    project_id: Option<String>,
    name: String,
    cron_expression: CronExpression,
    action_kind: AutomationActionKind,
    action_payload: Option<String>,
    enabled: bool,
    confirmed: bool,
    last_run_at_unix_ms: Option<i64>,
    next_run_at_unix_ms: Option<i64>,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl ScheduledRoutine {
    /// Validates fields and constructs a scheduled routine.
    pub fn new(params: ScheduledRoutineCreateParams) -> Result<Self, AutomationError> {
        if params.name.trim().is_empty() || params.name.len() > 120 {
            return Err(AutomationError::InvalidField("name".into()));
        }
        if let Some(pid) = params.project_id.as_ref()
            && pid.trim().is_empty()
        {
            return Err(AutomationError::InvalidField("project_id".into()));
        }
        if let Some(payload) = params.action_payload.as_ref()
            && payload.len() > 8_192
        {
            return Err(AutomationError::InvalidField("action_payload".into()));
        }
        Ok(Self {
            id: params.id,
            project_id: params.project_id,
            name: params.name,
            cron_expression: params.cron_expression,
            action_kind: params.action_kind,
            action_payload: params.action_payload,
            enabled: params.enabled,
            confirmed: params.confirmed,
            last_run_at_unix_ms: params.last_run_at_unix_ms,
            next_run_at_unix_ms: params.next_run_at_unix_ms,
            created_at_unix_ms: params.created_at_unix_ms,
            updated_at_unix_ms: params.updated_at_unix_ms,
        })
    }

    /// Stable routine identifier.
    #[must_use]
    pub fn id(&self) -> &ScheduledRoutineId {
        &self.id
    }

    /// Optional project id when scoped to one workspace.
    #[must_use]
    pub fn project_id(&self) -> Option<&str> {
        self.project_id.as_deref()
    }

    /// Human-readable routine name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Cron or interval schedule for invocations.
    #[must_use]
    pub fn cron_expression(&self) -> &CronExpression {
        &self.cron_expression
    }

    /// Action executed on each tick.
    #[must_use]
    pub const fn action_kind(&self) -> AutomationActionKind {
        self.action_kind
    }

    /// Optional action payload (for example a shell command).
    #[must_use]
    pub fn action_payload(&self) -> Option<&str> {
        self.action_payload.as_deref()
    }

    /// Whether scheduled runs are active.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Whether a person said that it may run by itself. The routines of earlier versions never
    /// did, so nobody expects them to.
    #[must_use]
    pub const fn confirmed(&self) -> bool {
        self.confirmed
    }

    /// Whether it runs by itself.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.enabled && self.confirmed
    }

    /// Epoch millis of the last run attempt.
    #[must_use]
    pub const fn last_run_at_unix_ms(&self) -> Option<i64> {
        self.last_run_at_unix_ms
    }

    /// Epoch millis of the next scheduled run.
    #[must_use]
    pub const fn next_run_at_unix_ms(&self) -> Option<i64> {
        self.next_run_at_unix_ms
    }

    /// Epoch millis when the routine was created.
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    /// Epoch millis when the routine was last mutated.
    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }

    /// Whether its time came and nothing ran yet.
    #[must_use]
    pub fn is_due(&self, now_unix_ms: i64) -> bool {
        self.is_active() && self.next_run_at_unix_ms.is_some_and(|next| next <= now_unix_ms)
    }

    /// Returns a copy that runs at another time.
    #[must_use]
    pub const fn with_next_run(mut self, next_run_at_unix_ms: Option<i64>) -> Self {
        self.next_run_at_unix_ms = next_run_at_unix_ms;
        self
    }

    /// Returns a copy with updated run timestamps.
    #[must_use]
    pub fn with_run_times(
        mut self,
        last_run_at_unix_ms: i64,
        next_run_at_unix_ms: Option<i64>,
        updated_at_unix_ms: i64,
    ) -> Self {
        self.last_run_at_unix_ms = Some(last_run_at_unix_ms);
        self.next_run_at_unix_ms = next_run_at_unix_ms;
        self.updated_at_unix_ms = updated_at_unix_ms;
        self
    }
}
