use orch_domain::ProviderQuotaSnapshot;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Wire DTO for `ProviderQuotaSnapshotDto`.
pub struct ProviderQuotaSnapshotDto {
    /// `provider_id` wire field.
    pub provider_id: String,
    /// `display_name` wire field.
    pub display_name: String,
    /// `window_5h_used_pct` wire field.
    pub window_5h_used_pct: Option<u8>,
    /// `window_weekly_used_pct` wire field.
    pub window_weekly_used_pct: Option<u8>,
    /// `remaining_balance_usd_micros` wire field.
    pub remaining_balance_usd_micros: Option<u64>,
    /// `status` wire field.
    pub status: String,
    /// `reset_at_unix_ms` wire field.
    pub reset_at_unix_ms: Option<i64>,
    /// `collected_at_unix_ms` wire field.
    pub collected_at_unix_ms: i64,
}

impl From<&ProviderQuotaSnapshot> for ProviderQuotaSnapshotDto {
    fn from(value: &ProviderQuotaSnapshot) -> Self {
        Self {
            provider_id: value.provider_id().to_owned(),
            display_name: value.display_name().to_owned(),
            window_5h_used_pct: value.window_5h_used_pct(),
            window_weekly_used_pct: value.window_weekly_used_pct(),
            remaining_balance_usd_micros: value.remaining_balance_usd_micros(),
            status: value.status().as_str().to_owned(),
            reset_at_unix_ms: value.reset_at_unix_ms(),
            collected_at_unix_ms: value.collected_at_unix_ms(),
        }
    }
}
