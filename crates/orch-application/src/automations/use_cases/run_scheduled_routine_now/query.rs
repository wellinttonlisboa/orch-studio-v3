//! [`RunScheduledRoutineNowQuery`].

/// Identifies a scheduled routine to run immediately.
#[derive(Debug, Clone)]
pub struct RunScheduledRoutineNowQuery {
    /// Routine id to execute.
    pub routine_id: String,
}
