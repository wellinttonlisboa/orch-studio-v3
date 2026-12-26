//! [`DeleteEventTriggerQuery`].

/// Identifies an event trigger to delete.
#[derive(Debug, Clone)]
pub struct DeleteEventTriggerQuery {
    /// Trigger id to remove.
    pub trigger_id: String,
}
