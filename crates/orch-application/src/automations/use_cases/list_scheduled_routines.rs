//! [`ListScheduledRoutinesHandler`].

use crate::automations::ports::ScheduledRoutineRepository;
use crate::shared::ports::PortError;
use orch_domain::ScheduledRoutine;

/// Filters for listing scheduled routines.
#[derive(Debug, Clone, Default)]
pub struct ListScheduledRoutinesQuery {
    /// When set, include global + project routines for this id.
    pub project_id: Option<String>,
}

/// Listed scheduled routines.
#[derive(Debug, Clone)]
pub struct ListScheduledRoutinesOutput {
    /// Matching routine rows.
    pub routines: Vec<ScheduledRoutine>,
}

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
