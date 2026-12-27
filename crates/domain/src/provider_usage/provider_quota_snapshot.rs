//! [`ProviderQuotaSnapshot`] live CLI quota probe.

use super::quota_status::QuotaStatus;

/// Point-in-time quota reading for one installed CLI provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderQuotaSnapshot {
    provider_id: String,
    display_name: String,
    window_5h_used_pct: Option<u8>,
    window_weekly_used_pct: Option<u8>,
    remaining_balance_usd_micros: Option<u64>,
    status: QuotaStatus,
    reset_at_unix_ms: Option<i64>,
    collected_at_unix_ms: i64,
}

/// Inputs for [`ProviderQuotaSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderQuotaSnapshotCreate {
    /// Stable provider identifier.
    pub provider_id: String,
    /// Human-readable provider label.
    pub display_name: String,
    /// Rolling five-hour quota usage percent when reported.
    pub window_5h_used_pct: Option<u8>,
    /// Weekly quota usage percent when reported.
    pub window_weekly_used_pct: Option<u8>,
    /// Remaining prepaid balance in USD micros when reported.
    pub remaining_balance_usd_micros: Option<u64>,
    /// Availability classification for this reading.
    pub status: QuotaStatus,
    /// Next quota reset instant when known.
    pub reset_at_unix_ms: Option<i64>,
    /// Wall-clock collection instant.
    pub collected_at_unix_ms: i64,
}

impl ProviderQuotaSnapshot {
    /// Builds a snapshot row.
    #[must_use]
    pub fn from_create(input: ProviderQuotaSnapshotCreate) -> Self {
        Self {
            provider_id: input.provider_id,
            display_name: input.display_name,
            window_5h_used_pct: input.window_5h_used_pct,
            window_weekly_used_pct: input.window_weekly_used_pct,
            remaining_balance_usd_micros: input.remaining_balance_usd_micros,
            status: input.status,
            reset_at_unix_ms: input.reset_at_unix_ms,
            collected_at_unix_ms: input.collected_at_unix_ms,
        }
    }

    /// Stable provider identifier.
    #[must_use]
    pub fn provider_id(&self) -> &str {
        &self.provider_id
    }

    /// Human-readable provider label.
    #[must_use]
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Rolling five-hour quota usage percent when reported.
    #[must_use]
    pub const fn window_5h_used_pct(&self) -> Option<u8> {
        self.window_5h_used_pct
    }

    /// Weekly quota usage percent when reported.
    #[must_use]
    pub const fn window_weekly_used_pct(&self) -> Option<u8> {
        self.window_weekly_used_pct
    }

    /// Remaining prepaid balance in USD micros when reported.
    #[must_use]
    pub const fn remaining_balance_usd_micros(&self) -> Option<u64> {
        self.remaining_balance_usd_micros
    }

    /// Availability classification for this reading.
    #[must_use]
    pub const fn status(&self) -> QuotaStatus {
        self.status
    }

    /// Next quota reset instant when known.
    #[must_use]
    pub const fn reset_at_unix_ms(&self) -> Option<i64> {
        self.reset_at_unix_ms
    }

    /// Wall-clock collection instant.
    #[must_use]
    pub const fn collected_at_unix_ms(&self) -> i64 {
        self.collected_at_unix_ms
    }
}
