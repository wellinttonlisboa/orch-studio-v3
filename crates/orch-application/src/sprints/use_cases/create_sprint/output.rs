//! Response payload.

use orch_domain::Sprint;

/// Persisted sprint aggregate.
/// Result payload.
pub struct CreateSprintOutput {
    /// Created sprint.
    pub sprint: Sprint,
}
