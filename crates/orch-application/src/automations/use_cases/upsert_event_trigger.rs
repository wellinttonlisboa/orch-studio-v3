//! [`UpsertEventTriggerHandler`].

use crate::automations::ports::EventTriggerRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{
    AutomationActionKind, AutomationEventKind, CardStage, EventTrigger, EventTriggerCreateParams,
    EventTriggerId,
};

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

/// Creates or updates an event trigger.
pub struct UpsertEventTriggerHandler<'a> {
    triggers: &'a dyn EventTriggerRepository,
    clock: &'a dyn Clock,
}

impl<'a> UpsertEventTriggerHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(triggers: &'a dyn EventTriggerRepository, clock: &'a dyn Clock) -> Self {
        Self { triggers, clock }
    }

    /// Validates fields and upserts the trigger.
    pub async fn handle(&self, query: UpsertEventTriggerQuery) -> Result<(), PortError> {
        let id = EventTriggerId::new(query.id).map_err(|e| PortError::Validation(e.to_string()))?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Validation("clock out of range".into()))?;
        let created_at = self
            .triggers
            .find_by_id(&id)
            .await?
            .map_or(now, |existing| existing.created_at_unix_ms());
        let event_kind = AutomationEventKind::from_str_token(&query.event_kind)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let stage_filter = match query.stage_filter {
            None => None,
            Some(raw) => Some(
                CardStage::from_work_token(&raw)
                    .ok_or_else(|| PortError::Validation(format!("invalid stage: {raw}")))?,
            ),
        };
        let action_kind = AutomationActionKind::from_str_token(&query.action_kind)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let trigger = EventTrigger::new(EventTriggerCreateParams {
            id,
            project_id: query.project_id,
            name: query.name,
            event_kind,
            stage_filter,
            action_kind,
            action_payload: query.action_payload,
            enabled: query.enabled,
            created_at_unix_ms: created_at,
            updated_at_unix_ms: now,
        })
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.triggers.upsert(&trigger).await
    }
}
