//! [`ScheduledRoutineRepository`].

use async_trait::async_trait;
use domain::{ScheduledRoutine, ScheduledRoutineId};

use crate::shared::ports::PortError;

/// Persisted scheduled automation routines.
#[async_trait]
pub trait ScheduledRoutineRepository: Send + Sync {
    /// Lists routines (global + optional project scope filter).
    async fn list(&self, project_id: Option<&str>) -> Result<Vec<ScheduledRoutine>, PortError>;

    /// Loads one routine when present.
    async fn find_by_id(
        &self,
        id: &ScheduledRoutineId,
    ) -> Result<Option<ScheduledRoutine>, PortError>;

    /// Inserts or replaces a routine row.
    async fn upsert(&self, routine: &ScheduledRoutine) -> Result<(), PortError>;

    /// Changes when a routine runs next, if it is still as it was read: a person may be saving it,
    /// or another window running it.
    async fn move_next_run(
        &self,
        routine: &ScheduledRoutine,
        next_run_at_unix_ms: Option<i64>,
    ) -> Result<bool, PortError>;

    /// Removes a routine by id.
    async fn delete(&self, id: &ScheduledRoutineId) -> Result<(), PortError>;
}
