//! [`GetProviderUsageOverviewHandler`].

use crate::journal::ports::JournalEntryRepository;
use crate::provider_usage::ports::ProviderUsageCollectorPort;
use crate::shared::ports::PortError;
use orch_domain::{DailyUsagePoint, ProviderQuotaSnapshot, UsageWindow};

/// Provider usage dashboard query.
#[derive(Debug, Clone)]
pub struct GetProviderUsageOverviewQuery {
    /// `window` input.
    pub window: UsageWindow,
    /// `project_id` input.
    pub project_id: Option<String>,
    /// `now_unix_ms` input.
    pub now_unix_ms: i64,
}

/// Combined spend series and quota snapshots.
#[derive(Debug, Clone)]
pub struct GetProviderUsageOverviewOutput {
    /// `daily_series` input.
    pub daily_series: Vec<DailyUsagePoint>,
    /// `quota_snapshots` input.
    pub quota_snapshots: Vec<ProviderQuotaSnapshot>,
}

/// Builds overview spend series and quota snapshots.
pub struct GetProviderUsageOverviewHandler<'a> {
    journal: &'a dyn JournalEntryRepository,
    quotas: &'a dyn ProviderUsageCollectorPort,
}

impl<'a> GetProviderUsageOverviewHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        journal: &'a dyn JournalEntryRepository,
        quotas: &'a dyn ProviderUsageCollectorPort,
    ) -> Self {
        Self { journal, quotas }
    }

    /// Returns chart data and quotas (quotas collected asynchronously).
    pub async fn handle(
        &self,
        query: GetProviderUsageOverviewQuery,
    ) -> Result<GetProviderUsageOverviewOutput, PortError> {
        let project_ref = query.project_id.as_deref();
        let daily_series = self
            .journal
            .list_daily_usage_series(query.window, query.now_unix_ms, project_ref)
            .await?;
        let quota_snapshots = self.quotas.collect_quotas().await?;
        Ok(GetProviderUsageOverviewOutput { daily_series, quota_snapshots })
    }
}
