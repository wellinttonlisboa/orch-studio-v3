//! Returns quota snapshots for registered CLIs (never fabricates usage).

use orch_application::agent::ports::AgentRegistry;
use orch_application::provider_usage::ports::ProviderUsageCollectorPort;
use orch_application::shared::ports::{Clock, PortError};
use orch_domain::{ProviderQuotaSnapshot, ProviderQuotaSnapshotCreate, QuotaStatus};

/// Emits `Unavailable` quota rows for each registered agent provider.
pub struct DetectedCliProviderUsageCollector {
    registry: std::sync::Arc<dyn AgentRegistry>,
    clock: std::sync::Arc<dyn Clock>,
}

impl DetectedCliProviderUsageCollector {
    /// Creates the collector.
    #[must_use]
    pub fn new(
        registry: std::sync::Arc<dyn AgentRegistry>,
        clock: std::sync::Arc<dyn Clock>,
    ) -> Self {
        Self { registry, clock }
    }
}

#[async_trait::async_trait]
impl ProviderUsageCollectorPort for DetectedCliProviderUsageCollector {
    async fn collect_quotas(&self) -> Result<Vec<ProviderQuotaSnapshot>, PortError> {
        let collected_at_unix_ms = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let mut rows = Vec::new();
        for provider in self.registry.providers() {
            let kind = provider.kind();
            let _detected = provider.detect().await?;
            rows.push(ProviderQuotaSnapshot::from_create(ProviderQuotaSnapshotCreate {
                provider_id: kind.slug().as_str().to_owned(),
                display_name: kind.label().to_owned(),
                window_5h_used_pct: None,
                window_weekly_used_pct: None,
                remaining_balance_usd_micros: None,
                status: QuotaStatus::Unavailable,
                reset_at_unix_ms: None,
                collected_at_unix_ms,
            }));
        }
        Ok(rows)
    }
}
