//! [`LocalRoutineCalendar`].

use application::automations::ports::RoutineCalendar;
use chrono::{DateTime, Datelike, Local, TimeZone};
use domain::CronExpression;

/// The 29th of February may be eight years away.
const LONGEST_WAIT_DAYS: usize = 366 * 8 + 1;

/// Reads schedules in the time zone of this computer.
pub struct LocalRoutineCalendar;

impl RoutineCalendar for LocalRoutineCalendar {
    fn next_after(&self, schedule: &CronExpression, after_unix_ms: i64) -> Option<i64> {
        next_in(&Local, schedule, after_unix_ms)
    }
}

fn next_in<Zone: TimeZone>(
    zone: &Zone,
    schedule: &CronExpression,
    after_unix_ms: i64,
) -> Option<i64> {
    if let Some(interval) = schedule.interval_ms() {
        return after_unix_ms.checked_add(interval);
    }
    let fields = schedule.fields()?;
    let after = zone.timestamp_millis_opt(after_unix_ms).single()?;
    let days = after.date_naive().iter_days().take(LONGEST_WAIT_DAYS);
    days.filter(|day| fields.has_day(day.month(), day.day(), day.weekday().num_days_from_sunday()))
        .flat_map(|day| fields.times().map(move |(hour, minute)| (day, hour, minute)))
        // A time that the change of clocks skips does not exist; one that repeats runs once.
        .filter_map(|(day, hour, minute)| {
            day.and_hms_opt(hour, minute, 0)?.and_local_timezone(zone.clone()).earliest()
        })
        .find(|time| *time > after)
        .map(|time: DateTime<Zone>| time.timestamp_millis())
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, FixedOffset};
    use domain::CronExpression;

    use super::next_in;

    fn next(schedule: &str, after: &str) -> Option<String> {
        let bahia = FixedOffset::west_opt(3 * 3600).expect("zone");
        let after = DateTime::parse_from_rfc3339(after).expect("moment").timestamp_millis();
        let schedule = CronExpression::parse(schedule).expect("schedule");
        let next = next_in(&bahia, &schedule, after)?;
        let next = DateTime::from_timestamp_millis(next).expect("next").with_timezone(&bahia);
        Some(next.format("%F %R").to_string())
    }

    #[test]
    fn the_next_time_is_in_the_hours_of_the_person() {
        let sunday = "2026-12-27T08:33:20-03:00";
        assert_eq!(next("0 9 * * 1", sunday).as_deref(), Some("2026-12-28 09:00"));
        assert_eq!(next("*/15 * * * *", sunday).as_deref(), Some("2026-12-27 08:45"));
        assert_eq!(next("0 0 1 1 *", sunday).as_deref(), Some("2027-01-01 00:00"));
        assert_eq!(next("@every 2h", sunday).as_deref(), Some("2026-12-27 10:33"));
        // The minute that is now does not come again today.
        let nine = "2026-12-28T09:00:00-03:00";
        assert_eq!(next("0 9 * * *", nine).as_deref(), Some("2026-12-29 09:00"));
    }

    #[test]
    fn a_rare_day_is_found_and_an_impossible_one_never_comes() {
        let now = "2096-03-01T00:00:00-03:00";
        assert_eq!(next("0 0 29 2 *", now).as_deref(), Some("2104-02-29 00:00"));
        assert_eq!(next("0 0 31 2 *", now), None);
    }
}
