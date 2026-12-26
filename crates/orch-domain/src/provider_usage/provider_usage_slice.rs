//! [`ProviderUsageSlice`] per-CLI daily totals.

/// One CLI provider's contribution on a calendar day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderUsageSlice {
    provider_id: String,
    cost_usd_micros: u64,
    input_tokens: u64,
    output_tokens: u64,
}

impl ProviderUsageSlice {
    /// Builds a slice row.
    #[must_use]
    pub fn new(
        provider_id: String,
        cost_usd_micros: u64,
        input_tokens: u64,
        output_tokens: u64,
    ) -> Self {
        Self { provider_id, cost_usd_micros, input_tokens, output_tokens }
    }

    /// CLI provider identifier.
    #[must_use]
    pub fn provider_id(&self) -> &str {
        &self.provider_id
    }

    /// Spend attributed to this provider in USD micros.
    #[must_use]
    pub const fn cost_usd_micros(&self) -> u64 {
        self.cost_usd_micros
    }

    /// Input tokens attributed to this provider.
    #[must_use]
    pub const fn input_tokens(&self) -> u64 {
        self.input_tokens
    }

    /// Output tokens attributed to this provider.
    #[must_use]
    pub const fn output_tokens(&self) -> u64 {
        self.output_tokens
    }
}
