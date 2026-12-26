//! [`DispatchAutomationEventQuery`].

#[derive(Debug, Clone)]
pub struct DispatchAutomationEventQuery {
    pub event_kind: String,
    pub project_id: String,
    pub card_id: Option<String>,
    pub stage: Option<String>,
}
