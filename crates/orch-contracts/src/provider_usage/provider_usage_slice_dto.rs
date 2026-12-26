use orch_domain::ProviderUsageSlice;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Wire DTO for `ProviderUsageSliceDto`.
pub struct ProviderUsageSliceDto {
    /// `provider_id` wire field.
    pub provider_id: String,
    /// `cost_usd_micros` wire field.
    pub cost_usd_micros: u64,
    /// `input_tokens` wire field.
    pub input_tokens: u64,
    /// `output_tokens` wire field.
    pub output_tokens: u64,
}

impl From<&ProviderUsageSlice> for ProviderUsageSliceDto {
    fn from(value: &ProviderUsageSlice) -> Self {
        Self {
            provider_id: value.provider_id().to_owned(),
            cost_usd_micros: value.cost_usd_micros(),
            input_tokens: value.input_tokens(),
            output_tokens: value.output_tokens(),
        }
    }
}
