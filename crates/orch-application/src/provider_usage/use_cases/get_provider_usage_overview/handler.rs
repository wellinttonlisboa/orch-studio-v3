//! [`GetProviderUsageOverviewHandler`].

use super::output::GetProviderUsageOverviewOutput;
use super::query::GetProviderUsageOverviewQuery;
use crate::journal::ports::JournalEntryRepository;
use crate::provider_usage::ports::ProviderUsageCollectorPort;
use crate::shared::ports::PortError;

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
