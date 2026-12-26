use orch_domain::DailyUsagePoint;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::provider_usage_slice_dto::ProviderUsageSliceDto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Wire DTO for `DailyUsagePointDto`.
pub struct DailyUsagePointDto {
    /// `date` wire field.
    pub date: String,
    /// `cost_usd_micros` wire field.
    pub cost_usd_micros: u64,
    /// `input_tokens` wire field.
    pub input_tokens: u64,
    /// `output_tokens` wire field.
    pub output_tokens: u64,
    /// `provider_breakdown` wire field.
    pub provider_breakdown: Vec<ProviderUsageSliceDto>,
}

impl From<&DailyUsagePoint> for DailyUsagePointDto {
    fn from(value: &DailyUsagePoint) -> Self {
        Self {
            date: value.date().to_owned(),
            cost_usd_micros: value.cost_usd_micros(),
            input_tokens: value.input_tokens(),
            output_tokens: value.output_tokens(),
            provider_breakdown: value
                .provider_breakdown()
                .iter()
                .map(ProviderUsageSliceDto::from)
                .collect(),
        }
    }
}
