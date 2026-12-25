//! [`UpdateProjectGitPolicyOutput`].

use orch_domain::{Project, ProjectGitPolicy};

/// Result of persisting git policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateProjectGitPolicyOutput {
    project: Project,
    policy: ProjectGitPolicy,
}

impl UpdateProjectGitPolicyOutput {
    /// Output parts.
    #[must_use]
    pub const fn new(project: Project, policy: ProjectGitPolicy) -> Self {
        Self { project, policy }
    }

    /// Registered project.
    #[must_use]
    pub const fn project(&self) -> &Project {
        &self.project
    }

    /// Stored policy.
    #[must_use]
    pub const fn policy(&self) -> &ProjectGitPolicy {
        &self.policy
    }
}
