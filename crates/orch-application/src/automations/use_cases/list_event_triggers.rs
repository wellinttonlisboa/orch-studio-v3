//! [`ListEventTriggersHandler`].

use crate::automations::ports::EventTriggerRepository;
use crate::shared::ports::PortError;
use orch_domain::{AutomationEventKind, EventTrigger};

/// Filters for listing event triggers.
#[derive(Debug, Clone, Default)]
pub struct ListEventTriggersQuery {
    /// When set, include global + project triggers for this id.
    pub project_id: Option<String>,
    /// Optional event kind token filter.
    pub event_kind: Option<String>,
}

/// Listed triggers.
#[derive(Debug, Clone)]
pub struct ListEventTriggersOutput {
    /// Matching rows.
    pub triggers: Vec<EventTrigger>,
}

/// Lists configured event triggers.
pub struct ListEventTriggersHandler<'a> {
    triggers: &'a dyn EventTriggerRepository,
}

impl<'a> ListEventTriggersHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(triggers: &'a dyn EventTriggerRepository) -> Self {
        Self { triggers }
    }

    /// Returns triggers matching optional project and event kind filters.
    pub async fn handle(
        &self,
        query: ListEventTriggersQuery,
    ) -> Result<ListEventTriggersOutput, PortError> {
        let event_kind = match query.event_kind {
            None => None,
            Some(raw) => Some(
                AutomationEventKind::from_str_token(&raw)
                    .map_err(|e| PortError::Validation(e.to_string()))?,
            ),
        };
        let rows = self.triggers.list(query.project_id.as_deref(), event_kind).await?;
        Ok(ListEventTriggersOutput { triggers: rows })
    }
}
