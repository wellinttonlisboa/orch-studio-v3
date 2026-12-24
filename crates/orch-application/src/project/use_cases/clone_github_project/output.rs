//! [`CloneGitHubProjectOutput`] result.

use orch_domain::{Project, ProjectInitResult};

/// Cloned and registered project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneGitHubProjectOutput {
    /// Registered project aggregate.
    pub project: Project,
    /// Initialization summary when Orch bootstrap ran.
    pub init_result: Option<ProjectInitResult>,
}
