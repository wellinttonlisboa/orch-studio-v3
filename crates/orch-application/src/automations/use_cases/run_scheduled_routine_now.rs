//! [`RunScheduledRoutineNowHandler`].

use crate::automations::ports::ScheduledRoutineRepository;
use crate::automations::use_cases::execute_automation_action::{
    ExecuteAutomationActionHandler, ExecuteAutomationActionInput,
};
use crate::shared::ports::{Clock, PortError};
use orch_domain::{AutomationRun, AutomationSourceKind, ScheduledRoutineId};

/// Identifies a scheduled routine to run immediately.
#[derive(Debug, Clone)]
pub struct RunScheduledRoutineNowQuery {
    /// Routine id to execute.
    pub routine_id: String,
}

/// Result of a manual scheduled routine invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunScheduledRoutineNowOutput {
    /// Persisted run history row.
    pub run: AutomationRun,
}

/// Executes one scheduled routine immediately and updates its run timestamps.
pub struct RunScheduledRoutineNowHandler<'a> {
    routines: &'a dyn ScheduledRoutineRepository,
    executor: ExecuteAutomationActionHandler<'a>,
    clock: &'a dyn Clock,
}

impl<'a> RunScheduledRoutineNowHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        routines: &'a dyn ScheduledRoutineRepository,
        executor: ExecuteAutomationActionHandler<'a>,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { routines, executor, clock }
    }

    /// Runs the routine action and persists the resulting history row.
    pub async fn handle(
        &self,
        query: RunScheduledRoutineNowQuery,
    ) -> Result<RunScheduledRoutineNowOutput, PortError> {
        let id = ScheduledRoutineId::new(query.routine_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let routine = self
            .routines
            .find_by_id(&id)
            .await?
            .ok_or_else(|| PortError::Validation("scheduled routine not found".into()))?;
        if !routine.enabled() {
            return Err(PortError::Validation("scheduled routine is disabled".into()));
        }
        let run_out = self
            .executor
            .handle(ExecuteAutomationActionInput {
                source_kind: AutomationSourceKind::Routine,
                source_id: routine.id().as_str().to_owned(),
                source_name: routine.name().to_owned(),
                project_id: routine.project_id().map(str::to_owned),
                card_id: None,
                action_kind: routine.action_kind(),
                action_payload: routine.action_payload().map(str::to_owned),
            })
            .await?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Validation("clock out of range".into()))?;
        let next = routine.cron_expression().next_run_after_ms(now);
        let updated = routine.with_run_times(now, next, now);
        self.routines.upsert(&updated).await?;
        Ok(RunScheduledRoutineNowOutput { run: run_out.run })
    }
}
