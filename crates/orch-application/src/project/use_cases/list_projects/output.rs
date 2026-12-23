//! Outbound read model.

use orch_domain::Project;

/// Result of [`super::handler::ListProjectsHandler`].
#[derive(Debug, Clone, PartialEq, Eq)]
/// Result payload.
pub struct ListProjectsOutput {
    /// Registered projects.
    pub projects: Vec<Project>,
}
