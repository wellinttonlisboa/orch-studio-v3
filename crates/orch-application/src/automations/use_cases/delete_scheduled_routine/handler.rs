//! [`DeleteScheduledRoutineHandler`].

use orch_domain::ScheduledRoutineId;

use super::query::DeleteScheduledRoutineQuery;
use crate::automations::ports::ScheduledRoutineRepository;
use crate::shared::ports::PortError;

pub struct DeleteScheduledRoutineHandler<'a> {
    routines: &'a dyn ScheduledRoutineRepository,
}

impl<'a> DeleteScheduledRoutineHandler<'a> {
    #[must_use]
    pub const fn new(routines: &'a dyn ScheduledRoutineRepository) -> Self {
        Self { routines }
    }

    pub async fn handle(&self, query: DeleteScheduledRoutineQuery) -> Result<(), PortError> {
        let id = ScheduledRoutineId::new(query.routine_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.routines.delete(&id).await
    }
}
