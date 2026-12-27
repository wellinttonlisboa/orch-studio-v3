//! [`PreviewScheduleHandler`].

use domain::CronExpression;

use crate::automations::ports::RoutineCalendar;
use crate::shared::ports::{Clock, PortError};

const SHOWN: usize = 3;

/// Tells when a schedule would run, before it is saved.
pub struct PreviewScheduleHandler<'a> {
    calendar: &'a dyn RoutineCalendar,
    clock: &'a dyn Clock,
}

impl<'a> PreviewScheduleHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(calendar: &'a dyn RoutineCalendar, clock: &'a dyn Clock) -> Self {
        Self { calendar, clock }
    }

    /// Its next times, in epoch millis. Empty when it is valid and never comes.
    pub fn handle(&self, schedule: &str) -> Result<Vec<i64>, PortError> {
        let schedule = CronExpression::parse(schedule).map_err(PortError::rejected)?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|_| PortError::Io("clock out of range".to_owned()))?;
        let next = |after: &i64| self.calendar.next_after(&schedule, *after);
        Ok(std::iter::successors(next(&now), next).take(SHOWN).collect())
    }
}
