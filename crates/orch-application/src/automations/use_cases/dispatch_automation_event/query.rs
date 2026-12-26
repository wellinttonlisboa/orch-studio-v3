//! [`DispatchAutomationEventQuery`].

/// Board event context used to match automation triggers.
#[derive(Debug, Clone)]
pub struct DispatchAutomationEventQuery {
    /// Event kind token (for example `card_stage_changed`).
    pub event_kind: String,
    /// Project where the event occurred.
    pub project_id: String,
    /// Optional card scope for card-scoped actions.
    pub card_id: Option<String>,
    /// Optional journey stage for transition events.
    pub stage: Option<String>,
}
