use orch_domain::JournalTelemetrySummary;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::journal_telemetry_bucket_dto::JournalTelemetryBucketDto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// Wire DTO for `JournalTelemetrySummaryDto`.
pub struct JournalTelemetrySummaryDto {
    /// `window` wire field.
    pub window: String,
    /// `by_agent_profile` wire field.
    pub by_agent_profile: Vec<JournalTelemetryBucketDto>,
    /// `by_stage` wire field.
    pub by_stage: Vec<JournalTelemetryBucketDto>,
}

impl From<&JournalTelemetrySummary> for JournalTelemetrySummaryDto {
    fn from(value: &JournalTelemetrySummary) -> Self {
        Self {
            window: value.window().as_str().to_owned(),
            by_agent_profile: value
                .by_agent_profile()
                .iter()
                .map(JournalTelemetryBucketDto::from)
                .collect(),
            by_stage: value.by_stage().iter().map(JournalTelemetryBucketDto::from).collect(),
        }
    }
}
