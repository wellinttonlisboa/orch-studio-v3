//! Plan reminder DTO.

use domain::PlanReminder;
use serde::{Deserialize, Serialize};
use specta::Type;

/// A run whose plan a person waits for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PlanReminderDto {
    /// The run that the limit stopped.
    pub run_id: String,
}

impl From<PlanReminder> for PlanReminderDto {
    fn from(value: PlanReminder) -> Self {
        Self { run_id: value.run_id.as_str().to_owned() }
    }
}
