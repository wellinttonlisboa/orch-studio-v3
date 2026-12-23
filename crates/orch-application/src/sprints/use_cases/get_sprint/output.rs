//! Response payload.

use orch_domain::Sprint;

/// Loaded sprint aggregate.
/// Result payload.
pub struct GetSprintOutput {
    /// Requested sprint.
    pub sprint: Sprint,
}
