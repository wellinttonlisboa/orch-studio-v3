//! [`ProviderUsageCollectorPort`] for live CLI quota probes.

use orch_domain::ProviderQuotaSnapshot;

use crate::shared::ports::PortError;

/// Asynchronously collects quota snapshots from installed CLIs.
#[async_trait::async_trait]
pub trait ProviderUsageCollectorPort: Send + Sync {
    /// Probes providers; returns `Unavailable` status when APIs are missing.
    async fn collect_quotas(&self) -> Result<Vec<ProviderQuotaSnapshot>, PortError>;
}
