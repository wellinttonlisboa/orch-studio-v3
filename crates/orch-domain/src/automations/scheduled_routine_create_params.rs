//! [`ScheduledRoutineCreateParams`].

use super::automation_action_kind::AutomationActionKind;
use super::cron_expression::CronExpression;
use super::scheduled_routine_id::ScheduledRoutineId;

/// Inputs to construct a [`super::scheduled_routine::ScheduledRoutine`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledRoutineCreateParams {
    pub id: ScheduledRoutineId,
    pub project_id: Option<String>,
    pub name: String,
    pub cron_expression: CronExpression,
    pub action_kind: AutomationActionKind,
    pub action_payload: Option<String>,
    pub enabled: bool,
    pub last_run_at_unix_ms: Option<i64>,
    pub next_run_at_unix_ms: Option<i64>,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}
