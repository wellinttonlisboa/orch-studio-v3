//! [`EventTrigger`] aggregate.

use crate::board::CardJourneyStep;

use super::automation_action_kind::AutomationActionKind;
use super::automation_error::AutomationError;
use super::automation_event_kind::AutomationEventKind;
use super::event_trigger_create_params::EventTriggerCreateParams;
use super::event_trigger_id::EventTriggerId;

/// Configured reaction to a delivery event (global or project scope).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventTrigger {
    id: EventTriggerId,
    project_id: Option<String>,
    name: String,
    event_kind: AutomationEventKind,
    stage_filter: Option<CardJourneyStep>,
    action_kind: AutomationActionKind,
    action_payload: Option<String>,
    enabled: bool,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl EventTrigger {
    /// Constructs a trigger with validated fields.
    pub fn new(params: EventTriggerCreateParams) -> Result<Self, AutomationError> {
        if params.name.trim().is_empty() || params.name.len() > 120 {
            return Err(AutomationError::InvalidField("name".into()));
        }
        if let Some(pid) = params.project_id.as_ref()
            && pid.trim().is_empty()
        {
            return Err(AutomationError::InvalidField("project_id".into()));
        }
        if let Some(payload) = params.action_payload.as_ref()
            && payload.len() > 8_192
        {
            return Err(AutomationError::InvalidField("action_payload".into()));
        }
        Ok(Self {
            id: params.id,
            project_id: params.project_id,
            name: params.name,
            event_kind: params.event_kind,
            stage_filter: params.stage_filter,
            action_kind: params.action_kind,
            action_payload: params.action_payload,
            enabled: params.enabled,
            created_at_unix_ms: params.created_at_unix_ms,
            updated_at_unix_ms: params.updated_at_unix_ms,
        })
    }

    /// Stable trigger identifier.
    #[must_use]
    pub fn id(&self) -> &EventTriggerId {
        &self.id
    }

    /// Optional project scope; global when absent.
    #[must_use]
    pub fn project_id(&self) -> Option<&str> {
        self.project_id.as_deref()
    }

    /// Human-readable trigger name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Board event that can fire this trigger.
    #[must_use]
    pub const fn event_kind(&self) -> AutomationEventKind {
        self.event_kind
    }

    /// Optional journey stage filter for transition events.
    #[must_use]
    pub const fn stage_filter(&self) -> Option<CardJourneyStep> {
        self.stage_filter
    }

    /// Action executed when the trigger matches.
    #[must_use]
    pub const fn action_kind(&self) -> AutomationActionKind {
        self.action_kind
    }

    /// Optional action payload (for example a shell command).
    #[must_use]
    pub fn action_payload(&self) -> Option<&str> {
        self.action_payload.as_deref()
    }

    /// Whether this trigger is eligible to run.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Epoch millis when the trigger was created.
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    /// Epoch millis when the trigger was last updated.
    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }

    /// Returns true when this trigger should run for the given scope and optional stage.
    #[must_use]
    pub fn matches_event(
        &self,
        event_kind: AutomationEventKind,
        project_id: &str,
        stage: Option<CardJourneyStep>,
    ) -> bool {
        if !self.enabled || self.event_kind != event_kind {
            return false;
        }
        match self.project_id.as_deref() {
            None => {}
            Some(pid) if pid == project_id => {}
            Some(_) => return false,
        }
        match (self.stage_filter, stage) {
            (None, _) => true,
            (Some(filter), Some(actual)) => filter == actual,
            (Some(_), None) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::CardJourneyStep;

    fn sample(id: &str, project: Option<&str>, stage: Option<CardJourneyStep>) -> EventTrigger {
        EventTrigger::new(EventTriggerCreateParams {
            id: EventTriggerId::new(id).expect("id"),
            project_id: project.map(str::to_owned),
            name: "t".into(),
            event_kind: AutomationEventKind::CardMoved,
            stage_filter: stage,
            action_kind: AutomationActionKind::RunDoctor,
            action_payload: None,
            enabled: true,
            created_at_unix_ms: 1,
            updated_at_unix_ms: 1,
        })
        .expect("trigger")
    }

    #[test]
    fn global_trigger_matches_any_project() {
        let trigger = sample("t1", None, None);
        assert!(trigger.matches_event(AutomationEventKind::CardMoved, "demo", None));
    }

    #[test]
    fn stage_filter_requires_stage() {
        let trigger = sample("t2", None, Some(CardJourneyStep::Implementation));
        assert!(!trigger.matches_event(AutomationEventKind::CardMoved, "demo", None));
        assert!(trigger.matches_event(
            AutomationEventKind::CardMoved,
            "demo",
            Some(CardJourneyStep::Implementation)
        ));
    }
}
