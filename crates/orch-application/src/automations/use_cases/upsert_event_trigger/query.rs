//! [`UpsertEventTriggerQuery`].

/// Upsert payload for an event trigger.
#[derive(Debug, Clone)]
pub struct UpsertEventTriggerQuery {
    /// Stable trigger identifier.
    pub id: String,
    /// Optional project scope; global when omitted.
    pub project_id: Option<String>,
    /// Display name in the automations UI.
    pub name: String,
    /// Board event kind token.
    pub event_kind: String,
    /// Optional journey stage filter.
    pub stage_filter: Option<String>,
    /// Action kind executed when the trigger matches.
    pub action_kind: String,
    /// Optional action payload.
    pub action_payload: Option<String>,
    /// Whether the trigger is enabled.
    pub enabled: bool,
}
