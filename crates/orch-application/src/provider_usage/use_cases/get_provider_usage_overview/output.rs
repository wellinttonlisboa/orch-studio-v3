//! [`GetProviderUsageOverviewOutput`].

use orch_domain::{DailyUsagePoint, ProviderQuotaSnapshot};

/// Combined spend series and quota snapshots.
#[derive(Debug, Clone)]
pub struct GetProviderUsageOverviewOutput {
    /// `daily_series` input.
    pub daily_series: Vec<DailyUsagePoint>,
    /// `quota_snapshots` input.
    pub quota_snapshots: Vec<ProviderQuotaSnapshot>,
}
