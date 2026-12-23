//! Token usage transport contract.

use orch_domain::TokenUsage;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Token statistics on the wire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct TokenUsageDto {
    /// Input / prompt tokens.
    pub input_tokens: u64,
    /// Output / completion tokens.
    pub output_tokens: u64,
    /// Cache read tokens when known.
    pub cache_read_tokens: Option<u64>,
    /// Cache write tokens when known.
    pub cache_write_tokens: Option<u64>,
    /// Optional USD cost.
    pub cost_usd: Option<f64>,
}

impl From<TokenUsage> for TokenUsageDto {
    fn from(value: TokenUsage) -> Self {
        Self {
            input_tokens: value.input_tokens(),
            output_tokens: value.output_tokens(),
            cache_read_tokens: value.cache_read_tokens(),
            cache_write_tokens: value.cache_write_tokens(),
            cost_usd: value.cost_usd(),
        }
    }
}

impl From<&TokenUsage> for TokenUsageDto {
    fn from(value: &TokenUsage) -> Self {
        Self::from(*value)
    }
}
