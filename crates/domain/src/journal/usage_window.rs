//! [`UsageWindow`] rolling chart range.

/// Rolling aggregation window for spend charts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UsageWindow {
    /// Last seven days inclusive of today.
    Days7,
    /// Last fourteen days.
    Days14,
    /// Last thirty days.
    Days30,
}

impl UsageWindow {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Days7 => "7d",
            Self::Days14 => "14d",
            Self::Days30 => "30d",
        }
    }

    /// Calendar day span (inclusive) for bucketing.
    #[must_use]
    pub const fn day_count(self) -> u32 {
        match self {
            Self::Days7 => 7,
            Self::Days14 => 14,
            Self::Days30 => 30,
        }
    }

    /// Parses `7d` | `14d` | `30d`.
    #[must_use]
    pub fn parse(token: &str) -> Option<Self> {
        match token.trim() {
            "7d" => Some(Self::Days7),
            "14d" => Some(Self::Days14),
            "30d" => Some(Self::Days30),
            _ => None,
        }
    }
}
