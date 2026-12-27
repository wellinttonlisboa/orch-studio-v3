//! [`UsageAmount`].

use super::TokenCounts;

/// Tokens, and an estimate of what they cost in the API. It is not the bill of a plan.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UsageAmount {
    /// Tokens.
    pub tokens: TokenCounts,
    /// What they cost, where it is known.
    pub cost_usd: f64,
    /// What reading from the cache spared, for the models with a known price.
    pub saved_usd: f64,
}

impl UsageAmount {
    /// Adds another one.
    pub fn add(&mut self, other: &Self) {
        self.tokens = self.tokens.plus(other.tokens);
        self.cost_usd += other.cost_usd;
        self.saved_usd += other.saved_usd;
    }
}
