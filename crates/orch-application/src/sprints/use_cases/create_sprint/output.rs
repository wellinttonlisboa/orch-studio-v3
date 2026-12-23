//! Response payload.

use orch_domain::Sprint;

/// Persisted sprint aggregate.
pub struct CreateSprintOutput {
    /// Created sprint.
    pub sprint: Sprint,
}
