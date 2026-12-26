//! [`ListScheduledRoutinesOutput`].

use orch_domain::ScheduledRoutine;

/// Listed scheduled routines.
#[derive(Debug, Clone)]
pub struct ListScheduledRoutinesOutput {
    /// Matching routine rows.
    pub routines: Vec<ScheduledRoutine>,
}
