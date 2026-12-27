//! [`UpsertScheduledRoutineHandler`].

use crate::automations::ports::{RoutineCalendar, ScheduledRoutineRepository};
use crate::shared::ports::{Clock, PortError};
use domain::{
    AutomationActionKind, CronExpression, ScheduledRoutine, ScheduledRoutineCreateParams,
    ScheduledRoutineId,
};

/// Upsert payload for a scheduled routine.
#[derive(Debug, Clone)]
pub struct UpsertScheduledRoutineQuery {
    /// Stable routine identifier.
    pub id: String,
    /// Optional project scope; global when omitted.
    pub project_id: Option<String>,
    /// Display name in the automations UI.
    pub name: String,
    /// Cron or `@every` schedule expression.
    pub cron_expression: String,
    /// Action kind executed on each tick.
    pub action_kind: String,
    /// Optional action payload.
    pub action_payload: Option<String>,
    /// Whether the routine is enabled.
    pub enabled: bool,
}

/// Creates or updates a scheduled automation routine.
pub struct UpsertScheduledRoutineHandler<'a> {
    routines: &'a dyn ScheduledRoutineRepository,
    calendar: &'a dyn RoutineCalendar,
    clock: &'a dyn Clock,
}

impl<'a> UpsertScheduledRoutineHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        routines: &'a dyn ScheduledRoutineRepository,
        calendar: &'a dyn RoutineCalendar,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { routines, calendar, clock }
    }

    /// Validates schedule fields and upserts the routine.
    pub async fn handle(&self, query: UpsertScheduledRoutineQuery) -> Result<(), PortError> {
        let id = ScheduledRoutineId::new(query.id).map_err(PortError::rejected)?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Io("clock out of range".to_owned()))?;
        let existing = self.routines.find_by_id(&id).await?;
        let created_at = existing.as_ref().map_or(now, ScheduledRoutine::created_at_unix_ms);
        let last_run = existing.as_ref().and_then(ScheduledRoutine::last_run_at_unix_ms);
        let cron = CronExpression::parse(&query.cron_expression).map_err(PortError::rejected)?;
        let next_run = self.calendar.next_after(&cron, now).filter(|_| query.enabled);
        let action_kind = AutomationActionKind::from_str_token(&query.action_kind)
            .map_err(PortError::rejected)?;
        let routine = ScheduledRoutine::new(ScheduledRoutineCreateParams {
            id,
            project_id: query.project_id,
            name: query.name,
            cron_expression: cron,
            action_kind,
            action_payload: query.action_payload,
            enabled: query.enabled,
            // Whoever saves it sees when it runs.
            confirmed: true,
            last_run_at_unix_ms: last_run,
            next_run_at_unix_ms: next_run,
            created_at_unix_ms: created_at,
            updated_at_unix_ms: now,
        })
        .map_err(PortError::rejected)?;
        self.routines.upsert(&routine).await
    }
}
