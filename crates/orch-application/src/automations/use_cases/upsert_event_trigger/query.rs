//! [`UpsertEventTriggerQuery`].

/// Upsert payload for an event trigger.
#[derive(Debug, Clone)]
pub struct UpsertEventTriggerQuery {
    pub id: String,
    pub project_id: Option<String>,
    pub name: String,
    pub event_kind: String,
    pub stage_filter: Option<String>,
    pub action_kind: String,
    pub action_payload: Option<String>,
    pub enabled: bool,
}
