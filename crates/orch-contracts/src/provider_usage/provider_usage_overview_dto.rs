use serde::{Deserialize, Serialize};
use specta::Type;

use super::daily_usage_point_dto::DailyUsagePointDto;
use super::provider_quota_snapshot_dto::ProviderQuotaSnapshotDto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Wire DTO for `ProviderUsageOverviewDto`.
pub struct ProviderUsageOverviewDto {
    /// `window` wire field.
    pub window: String,
    /// `daily_series` wire field.
    pub daily_series: Vec<DailyUsagePointDto>,
    /// `quota_snapshots` wire field.
    pub quota_snapshots: Vec<ProviderQuotaSnapshotDto>,
}
