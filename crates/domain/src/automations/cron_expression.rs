//! Cron and `@every` schedule validation.

use super::automation_error::AutomationError;

/// Parsed schedule after validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronExpression {
    raw: String,
}

impl CronExpression {
    /// Validates `raw` as a 5-field cron or `@every` interval expression.
    pub fn parse(raw: impl Into<String>) -> Result<Self, AutomationError> {
        let raw = raw.into();
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.len() > 120 {
            return Err(AutomationError::InvalidSchedule("length".into()));
        }
        if let Some(interval) = trimmed.strip_prefix("@every ") {
            parse_every_interval(interval)?;
            return Ok(Self { raw: trimmed.to_owned() });
        }
        validate_five_field_cron(trimmed)?;
        Ok(Self { raw: trimmed.to_owned() })
    }

    /// Original expression string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// Computes the next run timestamp after `now_unix_ms` when parseable.
    #[must_use]
    pub fn next_run_after_ms(&self, now_unix_ms: i64) -> Option<i64> {
        if let Some(interval) = self.raw.strip_prefix("@every ") {
            let delta = parse_every_interval_ms(interval).ok()?;
            return Some(now_unix_ms.saturating_add(delta));
        }
        // Coarse next minute for valid 5-field crons (full scheduler lives outside domain).
        let minute_ms = 60_000_i64;
        let next = now_unix_ms - (now_unix_ms % minute_ms) + minute_ms;
        Some(next)
    }
}

fn parse_every_interval(token: &str) -> Result<(), AutomationError> {
    parse_every_interval_ms(token).map(|_| ())
}

fn parse_every_interval_ms(token: &str) -> Result<i64, AutomationError> {
    let trimmed = token.trim();
    if trimmed.len() < 2 {
        return Err(AutomationError::InvalidSchedule("every".into()));
    }
    let (num, unit) = trimmed.split_at(trimmed.len() - 1);
    let value: i64 =
        num.trim().parse().map_err(|_| AutomationError::InvalidSchedule("every_value".into()))?;
    if value <= 0 {
        return Err(AutomationError::InvalidSchedule("every_zero".into()));
    }
    let multiplier = match unit {
        "s" => 1_000_i64,
        "m" => 60_000_i64,
        "h" => 3_600_000_i64,
        "d" => 86_400_000_i64,
        _ => return Err(AutomationError::InvalidSchedule("every_unit".into())),
    };
    Ok(value.saturating_mul(multiplier))
}

fn validate_five_field_cron(expression: &str) -> Result<(), AutomationError> {
    let fields: Vec<&str> = expression.split_whitespace().collect();
    if fields.len() != 5 {
        return Err(AutomationError::InvalidSchedule("fields".into()));
    }
    for field in fields {
        if field.is_empty() || field.len() > 32 {
            return Err(AutomationError::InvalidSchedule("field_len".into()));
        }
        if !field
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '*' | '/' | ',' | '-' | '?'))
        {
            return Err(AutomationError::InvalidSchedule("field_chars".into()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_every_hour() {
        let cron = CronExpression::parse("@every 1h").expect("valid");
        assert_eq!(cron.as_str(), "@every 1h");
        let next = cron.next_run_after_ms(1_000).expect("next");
        assert_eq!(next, 1_000 + 3_600_000);
    }

    #[test]
    fn rejects_invalid_cron() {
        assert!(CronExpression::parse("not a cron").is_err());
    }
}
