//! [`EventTriggerCreateParams`].

use crate::board::CardJourneyStep;

use super::automation_action_kind::AutomationActionKind;
use super::automation_event_kind::AutomationEventKind;
use super::event_trigger_id::EventTriggerId;

/// Inputs to construct an [`super::event_trigger::EventTrigger`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventTriggerCreateParams {
    /// Stable id.
    pub id: EventTriggerId,
    /// Global when `None`.
    pub project_id: Option<String>,
    /// Display name.
    pub name: String,
    /// Subscribed event kind.
    pub event_kind: AutomationEventKind,
    /// Optional journey stage filter.
    pub stage_filter: Option<CardJourneyStep>,
    /// Action to execute.
    pub action_kind: AutomationActionKind,
    /// Optional command / gate id payload.
    pub action_payload: Option<String>,
    /// When false the trigger is ignored.
    pub enabled: bool,
    /// Created timestamp.
    pub created_at_unix_ms: i64,
    /// Updated timestamp.
    pub updated_at_unix_ms: i64,
}
