//! [`EventTriggerRepository`].

use async_trait::async_trait;
use orch_domain::{AutomationEventKind, EventTrigger, EventTriggerId};

use crate::shared::ports::PortError;

/// Persisted event trigger configuration.
#[async_trait]
pub trait EventTriggerRepository: Send + Sync {
    /// Lists triggers, optionally scoped by project and event kind.
    async fn list(
        &self,
        project_id: Option<&str>,
        event_kind: Option<AutomationEventKind>,
    ) -> Result<Vec<EventTrigger>, PortError>;

    /// Loads one trigger when present.
    async fn find_by_id(&self, id: &EventTriggerId) -> Result<Option<EventTrigger>, PortError>;

    /// Inserts or replaces a trigger row.
    async fn upsert(&self, trigger: &EventTrigger) -> Result<(), PortError>;

    /// Removes a trigger by id.
    async fn delete(&self, id: &EventTriggerId) -> Result<(), PortError>;
}
