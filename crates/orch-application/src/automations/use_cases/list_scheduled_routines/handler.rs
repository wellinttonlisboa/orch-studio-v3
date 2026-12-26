//! [`ListScheduledRoutinesHandler`].

use super::output::ListScheduledRoutinesOutput;
use super::query::ListScheduledRoutinesQuery;
use crate::automations::ports::ScheduledRoutineRepository;
use crate::shared::ports::PortError;

pub struct ListScheduledRoutinesHandler<'a> {
    routines: &'a dyn ScheduledRoutineRepository,
}

impl<'a> ListScheduledRoutinesHandler<'a> {
    #[must_use]
    pub const fn new(routines: &'a dyn ScheduledRoutineRepository) -> Self {
        Self { routines }
    }

    pub async fn handle(
        &self,
        query: ListScheduledRoutinesQuery,
    ) -> Result<ListScheduledRoutinesOutput, PortError> {
        let rows = self.routines.list(query.project_id.as_deref()).await?;
        Ok(ListScheduledRoutinesOutput { routines: rows })
    }
}
