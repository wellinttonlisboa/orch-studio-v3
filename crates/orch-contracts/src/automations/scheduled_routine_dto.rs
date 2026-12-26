#![allow(missing_docs)]

use orch_domain::ScheduledRoutine;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ScheduledRoutineDto {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    pub name: String,
    pub cron_expression: String,
    pub action_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_payload: Option<String>,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = Option<f64>)]
    pub last_run_at_unix_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = Option<f64>)]
    pub next_run_at_unix_ms: Option<i64>,
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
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
            last_run_at_unix_ms: value.last_run_at_unix_ms(),
            next_run_at_unix_ms: value.next_run_at_unix_ms(),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UpsertScheduledRoutineBody {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    pub name: String,
    pub cron_expression: String,
    pub action_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_payload: Option<String>,
    pub enabled: bool,
}
