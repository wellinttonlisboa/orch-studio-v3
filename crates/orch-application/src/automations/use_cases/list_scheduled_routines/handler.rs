//! [`ListScheduledRoutinesHandler`].

use super::output::ListScheduledRoutinesOutput;
use super::query::ListScheduledRoutinesQuery;
use crate::automations::ports::ScheduledRoutineRepository;
use crate::shared::ports::PortError;

/// Lists configured scheduled routines.
pub struct ListScheduledRoutinesHandler<'a> {
    routines: &'a dyn ScheduledRoutineRepository,
}

impl<'a> ListScheduledRoutinesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(routines: &'a dyn ScheduledRoutineRepository) -> Self {
        Self { routines }
    }

    /// Returns global and project routines for the optional project filter.
    pub async fn handle(
        &self,
        query: ListScheduledRoutinesQuery,
    ) -> Result<ListScheduledRoutinesOutput, PortError> {
        let rows = self.routines.list(query.project_id.as_deref()).await?;
        Ok(ListScheduledRoutinesOutput { routines: rows })
    }
}
