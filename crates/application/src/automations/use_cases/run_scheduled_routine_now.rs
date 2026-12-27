//! [`RunScheduledRoutineNowHandler`].

use crate::automations::ports::{RoutineCalendar, ScheduledRoutineRepository};
use crate::automations::use_cases::execute_automation_action::{
    ExecuteAutomationActionHandler, ExecuteAutomationActionInput,
};
use crate::shared::ports::{Clock, PortError};
use domain::{AutomationRun, AutomationSourceKind, ScheduledRoutineId};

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
    calendar: &'a dyn RoutineCalendar,
    clock: &'a dyn Clock,
}

impl<'a> RunScheduledRoutineNowHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        routines: &'a dyn ScheduledRoutineRepository,
        executor: ExecuteAutomationActionHandler<'a>,
        calendar: &'a dyn RoutineCalendar,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { routines, executor, calendar, clock }
    }

    /// Runs the routine action and persists the resulting history row.
    pub async fn handle(
        &self,
        query: RunScheduledRoutineNowQuery,
    ) -> Result<RunScheduledRoutineNowOutput, PortError> {
        let id = ScheduledRoutineId::new(query.routine_id).map_err(PortError::rejected)?;
        let routine = self
            .routines
            .find_by_id(&id)
            .await?
            .ok_or_else(|| PortError::missing("automation.not_found", ""))?;
        if !routine.enabled() {
            return Err(PortError::invalid("automation.disabled", ""));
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
            .map_err(|_| PortError::Io("clock out of range".to_owned()))?;
        // It may have been changed or deleted meanwhile.
        if let Some(routine) = self.routines.find_by_id(&id).await? {
            let next = self.calendar.next_after(routine.cron_expression(), now);
            let next = next.filter(|_| routine.is_active());
            let updated_at = routine.updated_at_unix_ms();
            self.routines.upsert(&routine.with_run_times(now, next, updated_at)).await?;
        }
        Ok(RunScheduledRoutineNowOutput { run: run_out.run })
    }
}
