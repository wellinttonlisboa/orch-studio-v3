//! [`DeleteScheduledRoutineHandler`].

use crate::automations::ports::ScheduledRoutineRepository;
use crate::shared::ports::PortError;
use orch_domain::ScheduledRoutineId;

/// Identifies a scheduled routine to delete.
#[derive(Debug, Clone)]
pub struct DeleteScheduledRoutineQuery {
    /// Routine id to remove.
    pub routine_id: String,
}

/// Removes a persisted scheduled routine by id.
pub struct DeleteScheduledRoutineHandler<'a> {
    routines: &'a dyn ScheduledRoutineRepository,
}

impl<'a> DeleteScheduledRoutineHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(routines: &'a dyn ScheduledRoutineRepository) -> Self {
        Self { routines }
    }

    /// Deletes the routine identified in `query`.
    pub async fn handle(&self, query: DeleteScheduledRoutineQuery) -> Result<(), PortError> {
        let id = ScheduledRoutineId::new(query.routine_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.routines.delete(&id).await
    }
}
