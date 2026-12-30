//! [`UsagePeriod`].

/// How far back to look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsagePeriod {
    /// By hour.
    Day,
    /// By hour, from the local midnight of today until now.
    Today,
    /// By day, today included.
    Days(u32),
}

impl UsagePeriod {
    /// Reads `today`, `24h`, `7d`, `30d` or `90d`.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "today" => Some(Self::Today),
            "24h" => Some(Self::Day),
            "7d" => Some(Self::Days(7)),
            "30d" => Some(Self::Days(30)),
            "90d" => Some(Self::Days(90)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::UsagePeriod;

    #[test]
    fn today_is_a_period_of_its_own() {
        assert_eq!(UsagePeriod::parse("today"), Some(UsagePeriod::Today));
        assert_eq!(UsagePeriod::parse("24h"), Some(UsagePeriod::Day));
        assert_eq!(UsagePeriod::parse("week"), None);
    }
}
