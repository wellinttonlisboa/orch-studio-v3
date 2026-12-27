//! [`UsageCalendar`].

use domain::UsagePeriod;

/// Divides a period in days or hours, by the clock of this computer.
pub trait UsageCalendar: Send + Sync {
    /// Beginning of each piece, in order. The last one has `now`.
    fn starts(&self, period: UsagePeriod, now_unix_ms: u64) -> Vec<u64>;
}
