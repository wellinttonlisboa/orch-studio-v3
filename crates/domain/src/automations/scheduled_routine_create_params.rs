//! [`ScheduledRoutineCreateParams`].

use super::automation_action_kind::AutomationActionKind;
use super::cron_expression::CronExpression;
use super::scheduled_routine_id::ScheduledRoutineId;

/// Inputs to construct a [`super::scheduled_routine::ScheduledRoutine`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledRoutineCreateParams {
    /// Stable routine identifier.
    pub id: ScheduledRoutineId,
    /// Optional project scope; global when absent.
    pub project_id: Option<String>,
    /// Human-readable routine name.
    pub name: String,
    /// Parsed cron or `@every` schedule.
    pub cron_expression: CronExpression,
    /// Action executed on each tick.
    pub action_kind: AutomationActionKind,
    /// Optional payload (for example a shell command).
    pub action_payload: Option<String>,
    /// Whether the scheduler should invoke this routine.
    pub enabled: bool,
    /// Whether a person said that it may run by itself.
    pub confirmed: bool,
    /// Last successful or attempted run time.
    pub last_run_at_unix_ms: Option<i64>,
    /// Next scheduled invocation time.
    pub next_run_at_unix_ms: Option<i64>,
    /// Epoch millis when the routine was created.
    pub created_at_unix_ms: i64,
    /// Epoch millis when the routine was last updated.
    pub updated_at_unix_ms: i64,
}
