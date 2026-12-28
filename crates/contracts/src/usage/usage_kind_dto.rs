use domain::{TokenCounts, UsageKinds};
use serde::Serialize;
use specta::Type;

/// What tokens were for.
#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum UsageKindNameDto {
    /// Input that the model read for the first time.
    Input,
    /// Input read from the cache.
    Cached,
    /// Input written to the cache.
    Written,
    /// Output.
    Output,
    /// A cost that came as one number, of a model without a known price.
    Untold,
}

/// Consumption by what the tokens were for.
#[derive(Debug, Clone, Copy, Serialize, Type)]
pub struct UsageKindDto {
    /// What they were for.
    pub kind: UsageKindNameDto,
    /// How many.
    #[specta(type = f64)]
    pub tokens: u64,
    /// In US dollars.
    pub cost_usd: f64,
}

impl UsageKindDto {
    /// All of them, in the order that they are shown.
    #[must_use]
    pub fn all(tokens: &TokenCounts, costs: &UsageKinds) -> Vec<Self> {
        let written = tokens.written.saturating_add(tokens.written_long);
        [
            (UsageKindNameDto::Input, tokens.input, costs.input),
            (UsageKindNameDto::Cached, tokens.cached, costs.cached),
            (UsageKindNameDto::Written, written, costs.written),
            (UsageKindNameDto::Output, tokens.output, costs.output),
            (UsageKindNameDto::Untold, 0, costs.untold),
        ]
        .into_iter()
        .map(|(kind, tokens, cost_usd)| Self { kind, tokens, cost_usd })
        .collect()
    }
}
