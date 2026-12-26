//! [`DeleteEventTriggerHandler`].

use crate::automations::ports::EventTriggerRepository;
use crate::shared::ports::PortError;
use orch_domain::EventTriggerId;

/// Identifies an event trigger to delete.
#[derive(Debug, Clone)]
pub struct DeleteEventTriggerQuery {
    /// Trigger id to remove.
    pub trigger_id: String,
}

/// Removes a persisted event trigger by id.
pub struct DeleteEventTriggerHandler<'a> {
    triggers: &'a dyn EventTriggerRepository,
}

impl<'a> DeleteEventTriggerHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(triggers: &'a dyn EventTriggerRepository) -> Self {
        Self { triggers }
    }

    /// Deletes the trigger identified in `query`.
    pub async fn handle(&self, query: DeleteEventTriggerQuery) -> Result<(), PortError> {
        let id = EventTriggerId::new(query.trigger_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.triggers.delete(&id).await
    }
}
