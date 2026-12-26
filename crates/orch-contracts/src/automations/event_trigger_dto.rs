#![allow(missing_docs)]

use orch_domain::EventTrigger;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EventTriggerDto {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    pub name: String,
    pub event_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_filter: Option<String>,
    pub action_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_payload: Option<String>,
    pub enabled: bool,
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    #[specta(type = f64)]
    pub updated_at_unix_ms: i64,
}

impl From<&EventTrigger> for EventTriggerDto {
    fn from(value: &EventTrigger) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            project_id: value.project_id().map(str::to_owned),
            name: value.name().to_owned(),
            event_kind: value.event_kind().as_str().to_owned(),
            stage_filter: value.stage_filter().map(|step| step.as_str().to_owned()),
            action_kind: value.action_kind().as_str().to_owned(),
            action_payload: value.action_payload().map(str::to_owned),
            enabled: value.enabled(),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UpsertEventTriggerBody {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    pub name: String,
    pub event_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_filter: Option<String>,
    pub action_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_payload: Option<String>,
    pub enabled: bool,
}
