//! [`DeleteScheduledRoutineQuery`].

/// Identifies a scheduled routine to delete.
#[derive(Debug, Clone)]
pub struct DeleteScheduledRoutineQuery {
    /// Routine id to remove.
    pub routine_id: String,
}
