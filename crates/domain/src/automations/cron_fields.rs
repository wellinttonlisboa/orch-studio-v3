//! [`CronFields`].

use super::automation_error::AutomationError;

const MONTHS: [&str; 12] =
    ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"];
const WEEKDAYS: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

/// The five fields of a cron schedule: minute, hour, day of the month, month, and weekday.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronFields {
    minutes: u64,
    hours: u64,
    days: u64,
    months: u64,
    weekdays: u64,
    /// With both days of the month and weekdays, either one is enough, as cron always did.
    any_day: bool,
}

impl CronFields {
    pub(super) fn parse(raw: &str) -> Result<Self, AutomationError> {
        let refused = || AutomationError::InvalidSchedule(raw.to_owned());
        let fields: Vec<&str> = raw.split_whitespace().collect();
        let [minute, hour, day, month, weekday] = fields[..] else {
            return Err(refused());
        };
        let read = |field: &str, low: u32, high: u32, names: &[&str]| {
            field_values(field, low, high, names).ok_or_else(refused)
        };
        let weekdays = read(weekday, 0, 7, &WEEKDAYS)?;
        Ok(Self {
            minutes: read(minute, 0, 59, &[])?,
            hours: read(hour, 0, 23, &[])?,
            days: read(day, 1, 31, &[])?,
            months: read(month, 1, 12, &MONTHS)?,
            // Sunday is 0 and also 7.
            weekdays: (weekdays | (weekdays >> 7)) & 0x7f,
            any_day: !day.starts_with(['*', '?']) && !weekday.starts_with(['*', '?']),
        })
    }

    /// Whether it runs in a day. `weekday` counts from Sunday, which is 0.
    #[must_use]
    pub const fn has_day(&self, month: u32, day: u32, weekday: u32) -> bool {
        let (day, weekday) = (has(self.days, day), has(self.weekdays, weekday));
        has(self.months, month) && if self.any_day { day || weekday } else { day && weekday }
    }

    /// Times of a day when it runs, as hour and minute.
    pub fn times(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        let hours = (0..24).filter(|hour| has(self.hours, *hour));
        hours.flat_map(|hour| {
            (0..60).filter(|minute| has(self.minutes, *minute)).map(move |minute| (hour, minute))
        })
    }
}

const fn has(values: u64, value: u32) -> bool {
    values & (1 << value) != 0
}

/// Values of a field such as `*/15`, `1-5`, `MON,WED`, or `10-40/10`, one bit for each.
fn field_values(field: &str, low: u32, high: u32, names: &[&str]) -> Option<u64> {
    let value = |text: &str| -> Option<u32> {
        let named = names.iter().position(|name| name.eq_ignore_ascii_case(text));
        let number = match named {
            Some(at) => u32::try_from(at).ok()? + low,
            None => text.parse().ok()?,
        };
        (low..=high).contains(&number).then_some(number)
    };
    let mut values = 0;
    for part in field.split(',') {
        let (range, step) = match part.split_once('/') {
            Some((range, step)) => (range, step.parse::<usize>().ok().filter(|step| *step > 0)?),
            None => (part, 1),
        };
        let (first, last) = match range.split_once('-') {
            _ if range == "*" || range == "?" => (low, high),
            Some((first, last)) => (value(first)?, value(last)?),
            // `5/10` begins in 5 and goes on to the end.
            None if step > 1 => (value(range)?, high),
            None => (value(range)?, value(range)?),
        };
        if first > last {
            return None;
        }
        values |= (first..=last).step_by(step).fold(0, |bits, value| bits | (1 << value));
    }
    Some(values)
}

#[cfg(test)]
mod tests {
    use super::CronFields;

    fn times(raw: &str) -> Vec<(u32, u32)> {
        CronFields::parse(raw).expect(raw).times().collect()
    }

    #[test]
    fn fields_take_lists_ranges_and_steps() {
        assert_eq!(times("0 9 * * *"), [(9, 0)]);
        assert_eq!(times("*/20 8-9 * * *"), [(8, 0), (8, 20), (8, 40), (9, 0), (9, 20), (9, 40)]);
        assert_eq!(times("50/5,1 0 * * *"), [(0, 1), (0, 50), (0, 55)]);
    }

    #[test]
    fn days_follow_the_rules_of_cron() {
        let fields = |raw: &str| CronFields::parse(raw).expect(raw);
        let weekdays = fields("0 9 * * MON-FRI");
        assert!(weekdays.has_day(3, 14, 1) && !weekdays.has_day(3, 14, 0));
        // Either the first day of the month or a Friday.
        let either = fields("0 9 1 * 5");
        assert!(either.has_day(1, 1, 2) && either.has_day(1, 9, 5) && !either.has_day(1, 9, 4));
        assert!(fields("0 9 * jan 7").has_day(1, 9, 0));
        assert!(!fields("0 9 * jan 7").has_day(2, 9, 0));
    }

    #[test]
    fn what_means_nothing_is_refused() {
        for wrong in [
            "",
            "* * * *",
            "60 * * * *",
            "* 24 * * *",
            "* * 0 * *",
            "* * * 13 *",
            "* * * * 8",
            "5-1 * * * *",
            "*/0 * * * *",
            "a * * * *",
            "1,, * * * *",
        ] {
            assert!(CronFields::parse(wrong).is_err(), "{wrong}");
        }
    }
}
