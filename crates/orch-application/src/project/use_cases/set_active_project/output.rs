//! [`SetActiveProjectOutput`] result.

use orch_domain::Project;

/// Project with an updated `last_opened_at` timestamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetActiveProjectOutput {
    /// Saved project.
    pub project: Project,
}
