//! [`ProjectGitPolicyDto`].

use domain::ProjectGitPolicy;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Git policy on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectGitPolicyDto {
    /// Default remote name.
    pub default_remote: String,
    /// Integration base branch.
    pub default_base_branch: String,
    /// Optional branch prefix.
    pub branch_prefix: Option<String>,
    /// Branch naming template.
    pub branch_naming: Option<String>,
}

impl From<ProjectGitPolicy> for ProjectGitPolicyDto {
    fn from(policy: ProjectGitPolicy) -> Self {
        Self {
            default_remote: policy.default_remote().to_owned(),
            default_base_branch: policy.default_base_branch().to_owned(),
            branch_prefix: policy.branch_prefix().map(str::to_owned),
            branch_naming: policy.branch_naming_template().map(str::to_owned),
        }
    }
}
