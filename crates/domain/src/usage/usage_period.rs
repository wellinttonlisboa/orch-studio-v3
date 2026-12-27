//! [`UsagePeriod`].

/// How far back to look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsagePeriod {
    /// By hour.
    Day,
    /// By day, today included.
    Days(u32),
}

impl UsagePeriod {
    /// Reads `24h`, `7d`, `30d` or `90d`.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "24h" => Some(Self::Day),
            "7d" => Some(Self::Days(7)),
            "30d" => Some(Self::Days(30)),
            "90d" => Some(Self::Days(90)),
            _ => None,
        }
    }
}
