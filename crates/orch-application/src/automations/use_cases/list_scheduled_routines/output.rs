//! [`ListScheduledRoutinesOutput`].

use orch_domain::ScheduledRoutine;

#[derive(Debug, Clone)]
pub struct ListScheduledRoutinesOutput {
    pub routines: Vec<ScheduledRoutine>,
}
