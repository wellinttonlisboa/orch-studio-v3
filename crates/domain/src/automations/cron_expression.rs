//! Cron and `@every` schedules.

use super::automation_error::AutomationError;
use super::cron_fields::CronFields;

/// When a routine runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronExpression {
    raw: String,
    schedule: Schedule,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Schedule {
    Interval(i64),
    Calendar(CronFields),
    /// Earlier versions accepted schedules that mean nothing.
    Never,
}

impl CronExpression {
    /// Accepts five cron fields, in the time of the computer, or an `@every` interval.
    pub fn parse(raw: &str) -> Result<Self, AutomationError> {
        let raw = raw.trim();
        let schedule = match raw.strip_prefix("@every ") {
            Some(interval) => Schedule::Interval(interval_ms(interval)?),
            None => Schedule::Calendar(CronFields::parse(raw)?),
        };
        Ok(Self { raw: raw.to_owned(), schedule })
    }

    /// Reads one that was stored, which never runs when it is not valid.
    #[must_use]
    pub fn stored(raw: String) -> Self {
        Self::parse(&raw).unwrap_or(Self { raw, schedule: Schedule::Never })
    }

    /// Text that the person wrote.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// Time between runs, for an `@every` schedule.
    #[must_use]
    pub const fn interval_ms(&self) -> Option<i64> {
        match self.schedule {
            Schedule::Interval(interval) => Some(interval),
            Schedule::Calendar(_) | Schedule::Never => None,
        }
    }

    /// Days and times, for a cron schedule.
    #[must_use]
    pub const fn fields(&self) -> Option<&CronFields> {
        match &self.schedule {
            Schedule::Calendar(fields) => Some(fields),
            Schedule::Interval(_) | Schedule::Never => None,
        }
    }
}

fn interval_ms(token: &str) -> Result<i64, AutomationError> {
    let refused = || AutomationError::InvalidSchedule(token.to_owned());
    let token = token.trim();
    let unit = token.chars().next_back().ok_or_else(refused)?;
    let scale = match unit {
        's' => 1_000_i64,
        'm' => 60_000,
        'h' => 3_600_000,
        'd' => 86_400_000,
        _ => return Err(refused()),
    };
    let count: i64 = token.trim_end_matches(unit).trim().parse().map_err(|_| refused())?;
    if count <= 0 {
        return Err(refused());
    }
    count.checked_mul(scale).ok_or_else(refused)
}

#[cfg(test)]
mod tests {
    use super::CronExpression;

    #[test]
    fn an_interval_is_a_count_and_a_unit() {
        let every = |raw: &str| CronExpression::parse(raw).ok().and_then(|own| own.interval_ms());
        assert_eq!(every("@every 1h"), Some(3_600_000));
        assert_eq!(every(" @every 30m "), Some(1_800_000));
        for wrong in
            ["@every ", "@every h", "@every 0m", "@every -1h", "@every 9223372036854775807d"]
        {
            assert_eq!(every(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_stored_schedule_that_means_nothing_is_kept_and_never_runs() {
        assert!(CronExpression::parse("61 * * * *").is_err());
        let kept = CronExpression::stored("61 * * * *".to_owned());
        assert_eq!(kept.as_str(), "61 * * * *");
        assert!(kept.fields().is_none() && kept.interval_ms().is_none());
    }
}
