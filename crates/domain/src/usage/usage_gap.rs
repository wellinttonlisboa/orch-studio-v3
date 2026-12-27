//! [`UsageGap`].

/// Something that is missing from the numbers. It is told, and never counted as zero in silence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageGap {
    /// Runs whose CLI told no tokens, or not all of them.
    SilentRuns {
        /// Slug of the CLI.
        provider: String,
        /// How many.
        runs: u32,
    },
    /// Tokens of a model without a known price.
    UnknownPrice {
        /// Name of the model, empty when the CLI did not tell it.
        model: String,
        /// How many.
        tokens: u64,
    },
}
