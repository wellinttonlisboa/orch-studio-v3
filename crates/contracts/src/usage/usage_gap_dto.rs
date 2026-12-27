use domain::UsageGap;
use serde::Serialize;
use specta::Type;

/// Something that is missing from the numbers.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UsageGapDto {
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
        #[specta(type = f64)]
        tokens: u64,
    },
}

impl From<&UsageGap> for UsageGapDto {
    fn from(value: &UsageGap) -> Self {
        match value.clone() {
            UsageGap::SilentRuns { provider, runs } => Self::SilentRuns { provider, runs },
            UsageGap::UnknownPrice { model, tokens } => Self::UnknownPrice { model, tokens },
        }
    }
}
