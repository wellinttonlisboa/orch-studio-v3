//! [`InitializeProjectOutput`].

use orch_domain::ProjectInitResult;

/// Initialize handler result.
#[derive(Debug, Clone, PartialEq, Eq)]
/// Result payload.
pub struct InitializeProjectOutput {
    /// Bootstrap outcome including registered project.
    pub result: ProjectInitResult,
}
