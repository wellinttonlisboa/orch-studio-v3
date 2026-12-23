//! Response payload.

use orch_domain::Sprint;

/// Sprints in the requested scope.
pub struct ListSprintsOutput {
    /// Matching sprint list.
    pub sprints: Vec<Sprint>,
}
