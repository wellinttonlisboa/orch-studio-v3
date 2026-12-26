#![allow(missing_docs)]

use orch_domain::AutomationRun;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AutomationRunDto {
    pub id: String,
    pub source_kind: String,
    pub source_id: String,
    pub source_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    pub action_kind: String,
    pub status: String,
    pub summary: String,
    #[specta(type = f64)]
    pub duration_ms: u64,
    #[specta(type = f64)]
    pub started_at_unix_ms: i64,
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
            summary: value.summary().to_owned(),
            duration_ms: value.duration_ms(),
            started_at_unix_ms: value.started_at_unix_ms(),
            finished_at_unix_ms: value.finished_at_unix_ms(),
        }
    }
}
