//! HTTP DTOs for scheduled automation routines.

use domain::ScheduledRoutine;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Scheduled routine returned by list/upsert APIs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ScheduledRoutineDto {
    /// Stable routine identifier.
    pub id: String,
    /// Optional project scope; global when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Display name in the automations UI.
    pub name: String,
    /// Cron or `@every` schedule expression.
    pub cron_expression: String,
    /// Action kind executed on each tick.
    pub action_kind: String,
    /// Optional action payload (for example a shell command).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_payload: Option<String>,
    /// Whether the scheduler invokes this routine.
    pub enabled: bool,
    /// Whether a person said that it may run by itself.
    pub confirmed: bool,
    /// Epoch millis of the last run attempt.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = Option<f64>)]
    pub last_run_at_unix_ms: Option<i64>,
    /// Epoch millis of the next scheduled run.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = Option<f64>)]
    pub next_run_at_unix_ms: Option<i64>,
    /// Epoch millis when the routine was created.
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    /// Epoch millis when the routine was last updated.
    #[specta(type = f64)]
    pub updated_at_unix_ms: i64,
}

impl From<&ScheduledRoutine> for ScheduledRoutineDto {
    fn from(value: &ScheduledRoutine) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            project_id: value.project_id().map(str::to_owned),
            name: value.name().to_owned(),
            cron_expression: value.cron_expression().as_str().to_owned(),
            action_kind: value.action_kind().as_str().to_owned(),
            action_payload: value.action_payload().map(str::to_owned),
            enabled: value.enabled(),
            confirmed: value.confirmed(),
            last_run_at_unix_ms: value.last_run_at_unix_ms(),
            next_run_at_unix_ms: value.next_run_at_unix_ms(),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}

/// Request body for creating or updating a scheduled routine.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UpsertScheduledRoutineBody {
    /// Stable routine identifier.
    pub id: String,
    /// Optional project scope; global when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Display name in the automations UI.
    pub name: String,
    /// Cron or `@every` schedule expression.
    pub cron_expression: String,
    /// Action kind executed on each tick.
    pub action_kind: String,
    /// Optional action payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_payload: Option<String>,
    /// Whether the routine is enabled.
    pub enabled: bool,
}
