//! [`DailyUsagePoint`] chart series row.

use super::provider_usage_slice::ProviderUsageSlice;

/// Aggregated journal telemetry for one UTC calendar day (`YYYY-MM-DD`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyUsagePoint {
    date: String,
    cost_usd_micros: u64,
    input_tokens: u64,
    output_tokens: u64,
    provider_breakdown: Vec<ProviderUsageSlice>,
}

impl DailyUsagePoint {
    /// Builds a chart point.
    #[must_use]
    pub fn new(
        date: String,
        cost_usd_micros: u64,
        input_tokens: u64,
        output_tokens: u64,
        provider_breakdown: Vec<ProviderUsageSlice>,
    ) -> Self {
        Self { date, cost_usd_micros, input_tokens, output_tokens, provider_breakdown }
    }

    /// UTC calendar day (`YYYY-MM-DD`).
    #[must_use]
    pub fn date(&self) -> &str {
        &self.date
    }

    /// Total spend in USD micros for the day.
    #[must_use]
    pub const fn cost_usd_micros(&self) -> u64 {
        self.cost_usd_micros
    }

    /// Sum of input tokens for the day.
    #[must_use]
    pub const fn input_tokens(&self) -> u64 {
        self.input_tokens
    }

    /// Sum of output tokens for the day.
    #[must_use]
    pub const fn output_tokens(&self) -> u64 {
        self.output_tokens
    }

    /// Per-provider slices for the day.
    #[must_use]
    pub fn provider_breakdown(&self) -> &[ProviderUsageSlice] {
        &self.provider_breakdown
    }
}
