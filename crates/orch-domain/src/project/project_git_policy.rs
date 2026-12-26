//! Versionable git policy from `.orch-v3/project.toml`.

use super::error::ProjectError;

/// Git integration policy stored under `.orch-v3/project.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectGitPolicy {
    default_remote: String,
    default_base_branch: String,
    card_base_branches: Vec<(String, String)>,
    branch_prefix: Option<String>,
    branch_naming_template: Option<String>,
}

impl ProjectGitPolicy {
    /// Creates a policy when invariants hold.
    pub fn new(
        default_remote: impl Into<String>,
        default_base_branch: impl Into<String>,
        card_base_branches: Vec<(String, String)>,
        branch_prefix: Option<String>,
        branch_naming_template: Option<String>,
    ) -> Result<Self, ProjectError> {
        let default_remote = default_remote.into();
        let default_base_branch = default_base_branch.into();
        if default_remote.trim().is_empty() {
            return Err(ProjectError::InvalidGitPolicy(
                "default_remote cannot be empty".to_owned(),
            ));
        }
        if default_base_branch.trim().is_empty() {
            return Err(ProjectError::InvalidGitPolicy(
                "default_base_branch cannot be empty".to_owned(),
            ));
        }
        Ok(Self {
            default_remote,
            default_base_branch,
            card_base_branches,
            branch_prefix,
            branch_naming_template,
        })
    }

    /// Default remote name (usually `origin`).
    #[must_use]
    pub fn default_remote(&self) -> &str {
        &self.default_remote
    }

    /// Configured integration branch for worktrees.
    #[must_use]
    pub fn default_base_branch(&self) -> &str {
        &self.default_base_branch
    }

    /// Per card-type base branch overrides in stable order.
    #[must_use]
    pub fn card_base_branches(&self) -> &[(String, String)] {
        &self.card_base_branches
    }

    /// Optional branch prefix convention (e.g. `feat/`).
    #[must_use]
    pub fn branch_prefix(&self) -> Option<&str> {
        self.branch_prefix.as_deref()
    }

    /// Branch naming template (e.g. `{type}/{card_id}-{slug}`).
    #[must_use]
    pub fn branch_naming_template(&self) -> Option<&str> {
        self.branch_naming_template.as_deref()
    }
}
