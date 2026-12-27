use domain::UsageAmount;
use serde::Serialize;
use specta::Type;

/// Tokens, and an estimate of what they cost in the API.
#[derive(Debug, Clone, Copy, Serialize, Type)]
pub struct UsageAmountDto {
    /// Input that did not come from the cache.
    #[specta(type = f64)]
    pub input_tokens: u64,
    /// Input that came from the cache.
    #[specta(type = f64)]
    pub cached_tokens: u64,
    /// Output, reasoning included.
    #[specta(type = f64)]
    pub output_tokens: u64,
    /// In US dollars.
    pub cost_usd: f64,
    /// What the cache spared, in US dollars.
    pub saved_usd: f64,
}

impl From<&UsageAmount> for UsageAmountDto {
    fn from(value: &UsageAmount) -> Self {
        let tokens = value.tokens;
        Self {
            input_tokens: tokens
                .input
                .saturating_add(tokens.written)
                .saturating_add(tokens.written_long),
            cached_tokens: tokens.cached,
            output_tokens: tokens.output,
            cost_usd: value.cost_usd,
            saved_usd: value.saved_usd,
        }
    }
}
