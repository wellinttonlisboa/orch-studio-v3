//! [`TokenUsage`] for structured agent telemetry.

/// Token and optional cost statistics from an agent run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TokenUsage {
    input_tokens: u64,
    output_tokens: u64,
    cache_read_tokens: Option<u64>,
    cache_write_tokens: Option<u64>,
    cost_usd: Option<f64>,
}

impl TokenUsage {
    /// Builds usage metrics.
    #[must_use]
    pub const fn new(
        input_tokens: u64,
        output_tokens: u64,
        cache_read_tokens: Option<u64>,
        cache_write_tokens: Option<u64>,
        cost_usd: Option<f64>,
    ) -> Self {
        Self { input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, cost_usd }
    }

    /// Prompt / input tokens.
    #[must_use]
    pub const fn input_tokens(&self) -> u64 {
        self.input_tokens
    }

    /// Completion / output tokens.
    #[must_use]
    pub const fn output_tokens(&self) -> u64 {
        self.output_tokens
    }

    /// Cache read tokens when reported.
    #[must_use]
    pub const fn cache_read_tokens(&self) -> Option<u64> {
        self.cache_read_tokens
    }

    /// Cache write tokens when reported.
    #[must_use]
    pub const fn cache_write_tokens(&self) -> Option<u64> {
        self.cache_write_tokens
    }

    /// Estimated USD cost when reported.
    #[must_use]
    pub const fn cost_usd(&self) -> Option<f64> {
        self.cost_usd
    }
}
