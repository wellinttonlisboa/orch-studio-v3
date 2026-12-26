//! HTTP DTOs for board event automation triggers.

use orch_domain::EventTrigger;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Configured event trigger returned by list/upsert APIs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EventTriggerDto {
    /// Stable trigger identifier.
    pub id: String,
    /// Optional project scope; global when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Display name in the automations UI.
    pub name: String,
    /// Board event kind token (for example `card_stage_changed`).
    pub event_kind: String,
    /// Optional journey stage filter for transition events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_filter: Option<String>,
    /// Action kind executed when the trigger matches.
    pub action_kind: String,
    /// Optional action payload (for example a shell command).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_payload: Option<String>,
    /// Whether the trigger is eligible to run.
    pub enabled: bool,
    /// Epoch millis when the trigger was created.
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    /// Epoch millis when the trigger was last updated.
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

/// Request body for creating or updating an event trigger.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UpsertEventTriggerBody {
    /// Stable trigger identifier.
    pub id: String,
    /// Optional project scope; global when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Display name in the automations UI.
    pub name: String,
    /// Board event kind token.
    pub event_kind: String,
    /// Optional journey stage filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_filter: Option<String>,
    /// Action kind executed when the trigger matches.
    pub action_kind: String,
    /// Optional action payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_payload: Option<String>,
    /// Whether the trigger is enabled.
    pub enabled: bool,
}
