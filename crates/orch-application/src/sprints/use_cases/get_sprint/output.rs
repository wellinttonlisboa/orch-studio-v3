//! Response payload.

use orch_domain::Sprint;

/// Loaded sprint aggregate.
pub struct GetSprintOutput {
    /// Requested sprint.
    pub sprint: Sprint,
}
