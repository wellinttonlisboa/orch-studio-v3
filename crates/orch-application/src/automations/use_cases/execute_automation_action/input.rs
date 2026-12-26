//! [`ExecuteAutomationActionInput`].

use orch_domain::{AutomationActionKind, AutomationSourceKind};

/// One automation execution request.
#[derive(Debug, Clone)]
pub struct ExecuteAutomationActionInput {
    /// Trigger or routine origin.
    pub source_kind: AutomationSourceKind,
    /// Stable source id string.
    pub source_id: String,
    /// Display name of the source.
    pub source_name: String,
    /// Optional project scope.
    pub project_id: Option<String>,
    /// Optional card scope.
    pub card_id: Option<String>,
    /// Configured action.
    pub action_kind: AutomationActionKind,
    /// Optional action payload.
    pub action_payload: Option<String>,
}
