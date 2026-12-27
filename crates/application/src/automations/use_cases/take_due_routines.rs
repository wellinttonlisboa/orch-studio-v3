//! [`TakeDueRoutinesHandler`].

use crate::automations::ports::{RoutineCalendar, ScheduledRoutineRepository};
use crate::shared::ports::{Clock, PortError};

/// A time that passed longer ago was missed: the computer slept, or the app was closed.
const TOLERANCE_MS: i64 = 2 * 60 * 1000;

/// Finds the routines whose time came, and sets when each one runs next before it begins.
pub struct TakeDueRoutinesHandler<'a> {
    routines: &'a dyn ScheduledRoutineRepository,
    calendar: &'a dyn RoutineCalendar,
    clock: &'a dyn Clock,
}

impl<'a> TakeDueRoutinesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        routines: &'a dyn ScheduledRoutineRepository,
        calendar: &'a dyn RoutineCalendar,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { routines, calendar, clock }
    }

    /// Ids of the routines to run now. What was missed is not made up for.
    pub async fn handle(&self) -> Result<Vec<String>, PortError> {
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Io("clock out of range".to_owned()))?;
        let mut due = Vec::new();
        for routine in self.routines.list(None).await? {
            let waiting = routine.is_active() && routine.next_run_at_unix_ms().is_none();
            if !waiting && !routine.is_due(now) {
                continue;
            }
            let late = routine.next_run_at_unix_ms().is_none_or(|next| now - next > TOLERANCE_MS);
            let next = self.calendar.next_after(routine.cron_expression(), now);
            if waiting && next.is_none() {
                continue;
            }
            let id = routine.id().as_str().to_owned();
            let moved = self.routines.move_next_run(&routine, next).await?;
            if moved && !late {
                due.push(id);
            }
        }
        Ok(due)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;
    use domain::{
        AutomationActionKind, CronExpression, ScheduledRoutine, ScheduledRoutineCreateParams,
        ScheduledRoutineId,
    };

    use super::{Clock, PortError, RoutineCalendar, ScheduledRoutineRepository};
    use super::{TOLERANCE_MS, TakeDueRoutinesHandler};

    const NOW: i64 = 10_000_000;

    struct Now;
    impl Clock for Now {
        fn now_rfc3339(&self) -> String {
            String::new()
        }
        fn unix_millis(&self) -> u64 {
            NOW.unsigned_abs()
        }
    }
    struct Hourly;
    impl RoutineCalendar for Hourly {
        fn next_after(&self, schedule: &CronExpression, after: i64) -> Option<i64> {
            schedule.interval_ms().map(|interval| after + interval)
        }
    }
    struct Kept(Mutex<Vec<ScheduledRoutine>>);

    #[async_trait]
    impl ScheduledRoutineRepository for Kept {
        async fn list(&self, _: Option<&str>) -> Result<Vec<ScheduledRoutine>, PortError> {
            Ok(self.0.lock().expect("lock").clone())
        }
        async fn find_by_id(
            &self,
            _: &ScheduledRoutineId,
        ) -> Result<Option<ScheduledRoutine>, PortError> {
            Ok(None)
        }
        async fn upsert(&self, _: &ScheduledRoutine) -> Result<(), PortError> {
            Ok(())
        }
        async fn move_next_run(
            &self,
            routine: &ScheduledRoutine,
            next: Option<i64>,
        ) -> Result<bool, PortError> {
            let mut kept = self.0.lock().expect("lock");
            let own = kept.iter_mut().find(|own| own.id() == routine.id()).expect("routine");
            *own = routine.clone().with_next_run(next);
            drop(kept);
            Ok(true)
        }
        async fn delete(&self, _: &ScheduledRoutineId) -> Result<(), PortError> {
            Ok(())
        }
    }

    fn routine(id: &str, enabled: bool, confirmed: bool, next: Option<i64>) -> ScheduledRoutine {
        ScheduledRoutine::new(ScheduledRoutineCreateParams {
            id: ScheduledRoutineId::new(id).expect("id"),
            project_id: None,
            name: id.to_owned(),
            cron_expression: CronExpression::parse("@every 1h").expect("schedule"),
            action_kind: AutomationActionKind::RunDoctor,
            action_payload: None,
            enabled,
            confirmed,
            last_run_at_unix_ms: None,
            next_run_at_unix_ms: next,
            created_at_unix_ms: 1,
            updated_at_unix_ms: 1,
        })
        .expect("routine")
    }

    #[tokio::test]
    async fn only_what_is_on_time_runs_and_only_once() {
        let kept = Kept(Mutex::new(vec![
            routine("due", true, true, Some(NOW - 1)),
            routine("later", true, true, Some(NOW + 1)),
            routine("missed", true, true, Some(NOW - TOLERANCE_MS - 1)),
            routine("off", false, true, Some(NOW - 1)),
            routine("from-before", true, false, Some(NOW - 1)),
            routine("without-time", true, true, None),
        ]));
        let handler = TakeDueRoutinesHandler::new(&kept, &Hourly, &Now);
        assert_eq!(handler.handle().await.expect("due"), ["due"]);
        assert_eq!(handler.handle().await.expect("again"), [""; 0]);
        let kept = kept.0.lock().expect("lock").clone();
        let next: Vec<_> = kept.iter().map(ScheduledRoutine::next_run_at_unix_ms).collect();
        let hour = Some(NOW + 3_600_000);
        assert_eq!(next, [hour, Some(NOW + 1), hour, Some(NOW - 1), Some(NOW - 1), hour]);
    }
}
