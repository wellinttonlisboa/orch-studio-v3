//! [`ListEventTriggersOutput`].

use orch_domain::EventTrigger;

/// Listed triggers.
#[derive(Debug, Clone)]
pub struct ListEventTriggersOutput {
    /// Matching rows.
    pub triggers: Vec<EventTrigger>,
}
