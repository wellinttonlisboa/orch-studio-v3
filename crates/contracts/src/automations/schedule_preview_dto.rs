//! Schedule preview DTO.

use serde::{Deserialize, Serialize};
use specta::Type;

/// When a schedule would run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SchedulePreviewDto {
    /// Its next times, in epoch millis. Empty when it never comes.
    #[specta(type = Vec<f64>)]
    pub next_runs_unix_ms: Vec<i64>,
}
