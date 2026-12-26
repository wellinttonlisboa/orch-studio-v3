//! [`JournalTelemetryBucket`] aggregated journal metrics.

/// Per-dimension telemetry rollup (agent profile or journey stage).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalTelemetryBucket {
    key: String,
    run_count: u64,
    success_count: u64,
    total_duration_ms: u64,
    total_input_tokens: u64,
    total_output_tokens: u64,
    total_cost_usd_micros: u64,
}

impl JournalTelemetryBucket {
    /// Builds a bucket row.
    #[must_use]
    pub fn new(
        key: String,
        run_count: u64,
        success_count: u64,
        total_duration_ms: u64,
        total_input_tokens: u64,
        total_output_tokens: u64,
        total_cost_usd_micros: u64,
    ) -> Self {
        Self {
            key,
            run_count,
            success_count,
            total_duration_ms,
            total_input_tokens,
            total_output_tokens,
            total_cost_usd_micros,
        }
    }

    /// Dimension key (profile id or stage token).
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Total journal runs in the bucket.
    #[must_use]
    pub const fn run_count(&self) -> u64 {
        self.run_count
    }

    /// Runs that completed successfully.
    #[must_use]
    pub const fn success_count(&self) -> u64 {
        self.success_count
    }

    /// Success rate in basis points (0–10_000) when `run_count > 0`.
    #[must_use]
    pub fn success_rate_basis_points(&self) -> u16 {
        if self.run_count == 0 {
            return 0;
        }
        let numerator = self.success_count.saturating_mul(10_000);
        let basis = numerator / self.run_count;
        u16::try_from(basis.min(u64::from(u16::MAX))).unwrap_or(u16::MAX)
    }

    /// Sum of run durations in milliseconds.
    #[must_use]
    pub const fn total_duration_ms(&self) -> u64 {
        self.total_duration_ms
    }

    /// Sum of input tokens.
    #[must_use]
    pub const fn total_input_tokens(&self) -> u64 {
        self.total_input_tokens
    }

    /// Sum of output tokens.
    #[must_use]
    pub const fn total_output_tokens(&self) -> u64 {
        self.total_output_tokens
    }

    /// Sum of cost in USD micros.
    #[must_use]
    pub const fn total_cost_usd_micros(&self) -> u64 {
        self.total_cost_usd_micros
    }
}
