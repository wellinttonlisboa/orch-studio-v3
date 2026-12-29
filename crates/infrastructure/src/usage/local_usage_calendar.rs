//! [`LocalUsageCalendar`].

use application::usage::ports::UsageCalendar;
use chrono::{Days, Local, TimeZone};
use domain::UsagePeriod;

const HOUR_MS: u64 = 60 * 60 * 1_000;

/// Days in the time zone of this computer.
pub struct LocalUsageCalendar;

impl UsageCalendar for LocalUsageCalendar {
    fn starts(&self, period: UsagePeriod, now_unix_ms: u64) -> Vec<u64> {
        starts_in(&Local, period, now_unix_ms)
    }
}

fn starts_in<Zone: TimeZone>(zone: &Zone, period: UsagePeriod, now_unix_ms: u64) -> Vec<u64> {
    match period {
        UsagePeriod::Day => {
            let current = now_unix_ms - now_unix_ms % HOUR_MS;
            (0..24).rev().map(|back| current.saturating_sub(back * HOUR_MS)).collect()
        }
        UsagePeriod::Today => hours_since_midnight(zone, now_unix_ms),
        UsagePeriod::Days(days) => days_until(zone, days, now_unix_ms),
    }
}

fn local_now<Zone: TimeZone>(zone: &Zone, now_unix_ms: u64) -> Option<chrono::DateTime<Zone>> {
    i64::try_from(now_unix_ms).ok().and_then(|own| zone.timestamp_millis_opt(own).single())
}

fn midnight_of<Zone: TimeZone>(zone: &Zone, day: chrono::NaiveDate) -> Option<u64> {
    // Where the clocks change at midnight, the day begins at the first hour that exists.
    let start = (0..3).find_map(|hour| {
        day.and_hms_opt(hour, 0, 0)?.and_local_timezone(zone.clone()).earliest()
    })?;
    u64::try_from(start.timestamp_millis()).ok()
}

fn days_until<Zone: TimeZone>(zone: &Zone, days: u32, now_unix_ms: u64) -> Vec<u64> {
    let Some(today) = local_now(zone, now_unix_ms).map(|own| own.date_naive()) else {
        return Vec::new();
    };
    (0..u64::from(days))
        .rev()
        .filter_map(|back| today.checked_sub_days(Days::new(back)))
        .filter_map(|day| midnight_of(zone, day))
        .collect()
}

fn hours_since_midnight<Zone: TimeZone>(zone: &Zone, now_unix_ms: u64) -> Vec<u64> {
    let Some(now) = local_now(zone, now_unix_ms) else { return Vec::new() };
    let Some(midnight) = midnight_of(zone, now.date_naive()) else { return Vec::new() };
    let current = now_unix_ms - now_unix_ms % HOUR_MS;
    if current < midnight {
        return vec![midnight];
    }
    let hours = (current - midnight) / HOUR_MS;
    (0..=hours).map(|step| midnight + step * HOUR_MS).collect()
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    #[test]
    fn days_begin_at_the_local_midnight_and_hours_at_the_hour() {
        let zone = FixedOffset::west_opt(3 * 3_600).expect("zone");
        let at = |day, hour, minute| {
            let time = zone.with_ymd_and_hms(2026, 12, day, hour, minute, 0).single();
            u64::try_from(time.expect("time").timestamp_millis()).expect("positive")
        };
        // It is already the 28th in UTC.
        let days = starts_in(&zone, UsagePeriod::Days(7), at(27, 22, 30));
        assert_eq!((days.len(), days[0], days[6]), (7, at(21, 0, 0), at(27, 0, 0)));
        let hours = starts_in(&zone, UsagePeriod::Day, at(27, 22, 30));
        assert_eq!((hours.len(), hours[0], hours[23]), (24, at(26, 23, 0), at(27, 22, 0)));
        let today = starts_in(&zone, UsagePeriod::Today, at(27, 22, 30));
        assert_eq!(
            (today.len(), today[0], today[today.len() - 1]),
            (23, at(27, 0, 0), at(27, 22, 0))
        );
        let dawn = starts_in(&zone, UsagePeriod::Today, at(27, 0, 10));
        assert_eq!(dawn, vec![at(27, 0, 0)]);
    }
}
