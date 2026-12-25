//! [`UpdateProjectGitPolicyQuery`].

use orch_domain::UpdateProjectGitPolicy;

/// Updates git policy for one registered project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateProjectGitPolicyQuery {
    project_id: String,
    update: UpdateProjectGitPolicy,
}

impl UpdateProjectGitPolicyQuery {
    /// Query parts.
    #[must_use]
    pub const fn new(project_id: String, update: UpdateProjectGitPolicy) -> Self {
        Self { project_id, update }
    }

    /// Registry id.
    #[must_use]
    pub fn project_id(&self) -> &str {
        &self.project_id
    }

    /// Validated update.
    #[must_use]
    pub const fn update(&self) -> &UpdateProjectGitPolicy {
        &self.update
    }
}
