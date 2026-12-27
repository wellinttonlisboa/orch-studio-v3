//! Command values for updating stored git policy.

use super::error::ProjectError;
use super::project_git_policy::ProjectGitPolicy;

/// Validated git policy update for a registered project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateProjectGitPolicy {
    policy: ProjectGitPolicy,
}

impl UpdateProjectGitPolicy {
    /// Creates an update payload after domain validation.
    pub fn new(
        default_remote: impl Into<String>,
        default_base_branch: impl Into<String>,
        card_base_branches: Vec<(String, String)>,
        branch_prefix: Option<String>,
        branch_naming_template: Option<String>,
    ) -> Result<Self, ProjectError> {
        let policy = ProjectGitPolicy::new(
            default_remote,
            default_base_branch,
            card_base_branches,
            branch_prefix,
            branch_naming_template,
        )?;
        Ok(Self { policy })
    }

    /// Policy to persist.
    #[must_use]
    pub fn policy(&self) -> &ProjectGitPolicy {
        &self.policy
    }
}
