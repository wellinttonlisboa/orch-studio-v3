use orch_domain::JournalTelemetryBucket;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Wire DTO for `JournalTelemetryBucketDto`.
pub struct JournalTelemetryBucketDto {
    /// `key` wire field.
    pub key: String,
    /// `run_count` wire field.
    pub run_count: u64,
    /// `success_rate_basis_points` wire field.
    pub success_rate_basis_points: u16,
    /// `total_duration_ms` wire field.
    pub total_duration_ms: u64,
    /// `total_input_tokens` wire field.
    pub total_input_tokens: u64,
    /// `total_output_tokens` wire field.
    pub total_output_tokens: u64,
    /// `total_cost_usd_micros` wire field.
    pub total_cost_usd_micros: u64,
}

impl From<&JournalTelemetryBucket> for JournalTelemetryBucketDto {
    fn from(value: &JournalTelemetryBucket) -> Self {
        Self {
            key: value.key().to_owned(),
            run_count: value.run_count(),
            success_rate_basis_points: value.success_rate_basis_points(),
            total_duration_ms: value.total_duration_ms(),
            total_input_tokens: value.total_input_tokens(),
            total_output_tokens: value.total_output_tokens(),
            total_cost_usd_micros: value.total_cost_usd_micros(),
        }
    }
}
