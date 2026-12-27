//! [`ModelPrice`].

use super::TokenCounts;

/// Price of a model in its API, in US dollars for a million tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelPrice {
    /// Input that is read for the first time.
    pub input: f64,
    /// Output.
    pub output: f64,
    /// Input read from the cache.
    pub cached: f64,
    /// Input written to the cache for some minutes.
    pub written: f64,
    /// Input written to the cache for an hour.
    pub written_long: f64,
}

impl ModelPrice {
    /// What the tokens cost.
    #[must_use]
    pub fn cost(&self, tokens: &TokenCounts) -> f64 {
        dollars(tokens.input, self.input)
            + dollars(tokens.cached, self.cached)
            + dollars(tokens.written, self.written)
            + dollars(tokens.written_long, self.written_long)
            + dollars(tokens.output, self.output)
    }

    /// What reading from the cache spared.
    #[must_use]
    pub fn saved(&self, tokens: &TokenCounts) -> f64 {
        dollars(tokens.cached, (self.input - self.cached).max(0.0))
    }
}

// Tokens of a period are far from where a float loses one.
#[allow(clippy::cast_precision_loss)]
fn dollars(tokens: u64, price: f64) -> f64 {
    tokens as f64 * price / 1_000_000.0
}
