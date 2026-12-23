//! Response payload.

use orch_domain::Sprint;

/// Sprints in the requested scope.
/// Result payload.
pub struct ListSprintsOutput {
    /// Matching sprint list.
    pub sprints: Vec<Sprint>,
}
