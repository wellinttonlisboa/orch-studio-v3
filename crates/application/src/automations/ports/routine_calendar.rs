//! [`RoutineCalendar`] outbound port.

use domain::CronExpression;

/// The calendar and the time zone of this computer.
pub trait RoutineCalendar: Send + Sync {
    /// First time of a schedule after a moment, both in epoch millis. Nothing when it never comes.
    fn next_after(&self, schedule: &CronExpression, after_unix_ms: i64) -> Option<i64>;
}
