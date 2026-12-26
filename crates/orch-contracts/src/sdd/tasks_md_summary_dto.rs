//! `tasks.md` checklist summary wire type.

use orch_domain::TasksMdSummary;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Task checklist aggregate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TasksMdSummaryDto {
    /// Total tasks.
    pub total: u32,
    /// Completed tasks.
    pub completed: u32,
}

impl From<TasksMdSummary> for TasksMdSummaryDto {
    fn from(value: TasksMdSummary) -> Self {
        Self { total: value.total, completed: value.completed }
    }
}
