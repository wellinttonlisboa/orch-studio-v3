//! [`DispatchAutomationEventHandler`].

use crate::automations::ports::EventTriggerRepository;
use crate::automations::use_cases::execute_automation_action::{
    ExecuteAutomationActionHandler, ExecuteAutomationActionInput,
};
use crate::shared::ports::PortError;
use orch_domain::{AutomationEventKind, AutomationRun, AutomationSourceKind, CardStage};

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

/// Automation runs recorded for every trigger that matched the event.
#[derive(Debug, Clone)]
pub struct DispatchAutomationEventOutput {
    /// History rows produced by this dispatch.
    pub runs: Vec<AutomationRun>,
}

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
                CardStage::from_work_token(&raw)
                    .ok_or_else(|| PortError::Validation(format!("invalid stage: {raw}")))?,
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
