//! [`DispatchAutomationEventHandler`].

use orch_domain::{AutomationEventKind, AutomationSourceKind, CardJourneyStep};

use super::output::DispatchAutomationEventOutput;
use super::query::DispatchAutomationEventQuery;
use crate::automations::ports::EventTriggerRepository;
use crate::automations::use_cases::execute_automation_action::{
    ExecuteAutomationActionHandler, ExecuteAutomationActionInput,
};
use crate::shared::ports::PortError;

/// Matches board events to triggers and executes each matching action.
pub struct DispatchAutomationEventHandler<'a> {
    triggers: &'a dyn EventTriggerRepository,
    executor: ExecuteAutomationActionHandler<'a>,
}

impl<'a> DispatchAutomationEventHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        triggers: &'a dyn EventTriggerRepository,
        executor: ExecuteAutomationActionHandler<'a>,
    ) -> Self {
        Self { triggers, executor }
    }

    /// Runs all enabled triggers that match the event context.
    pub async fn handle(
        &self,
        query: DispatchAutomationEventQuery,
    ) -> Result<DispatchAutomationEventOutput, PortError> {
        let event_kind = AutomationEventKind::from_str_token(&query.event_kind)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let stage = match query.stage {
            None => None,
            Some(raw) => Some(
                CardJourneyStep::from_str_token(&raw)
                    .ok_or_else(|| PortError::Validation(format!("invalid journey step: {raw}")))?,
            ),
        };
        let triggers =
            self.triggers.list(Some(query.project_id.as_str()), Some(event_kind)).await?;
        let mut runs = Vec::new();
        for trigger in triggers {
            if !trigger.matches_event(event_kind, &query.project_id, stage) {
                continue;
            }
            let out = self
                .executor
                .handle(ExecuteAutomationActionInput {
                    source_kind: AutomationSourceKind::Trigger,
                    source_id: trigger.id().as_str().to_owned(),
                    source_name: trigger.name().to_owned(),
                    project_id: trigger
                        .project_id()
                        .map(str::to_owned)
                        .or_else(|| Some(query.project_id.clone())),
                    card_id: query.card_id.clone(),
                    action_kind: trigger.action_kind(),
                    action_payload: trigger.action_payload().map(str::to_owned),
                })
                .await?;
            runs.push(out.run);
        }
        Ok(DispatchAutomationEventOutput { runs })
    }
}
