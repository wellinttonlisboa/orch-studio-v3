//! [`UsageKinds`].

use super::{ModelPrice, TokenCounts};

/// The cost by what the tokens were for, in US dollars.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UsageKinds {
    /// Input that the model read for the first time.
    pub input: f64,
    /// Input read from the cache.
    pub cached: f64,
    /// Input written to the cache.
    pub written: f64,
    /// Output.
    pub output: f64,
    /// Of models without a known price, whose cost the CLI told as one number.
    pub untold: f64,
}

impl UsageKinds {
    /// Splits a cost. The one that a CLI told may not be the one of the prices: then each kind keeps
    /// its share.
    pub(super) fn of(cost: f64, tokens: &TokenCounts, price: Option<ModelPrice>) -> Self {
        let Some((price, estimate)) =
            price.map(|own| (own, own.cost(tokens))).filter(|(_, estimate)| *estimate > 0.0)
        else {
            return Self { untold: cost, ..Self::default() };
        };
        let part = |only: TokenCounts| price.cost(&only) * cost / estimate;
        let none = TokenCounts::default();
        Self {
            input: part(TokenCounts { input: tokens.input, ..none }),
            cached: part(TokenCounts { cached: tokens.cached, ..none }),
            written: part(TokenCounts {
                written: tokens.written,
                written_long: tokens.written_long,
                ..none
            }),
            output: part(TokenCounts { output: tokens.output, ..none }),
            untold: 0.0,
        }
    }

    pub(super) fn add(&mut self, other: &Self) {
        self.input += other.input;
        self.cached += other.cached;
        self.written += other.written;
        self.output += other.output;
        self.untold += other.untold;
    }
}
