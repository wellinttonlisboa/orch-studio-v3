//! [`ProjectGitPolicyDto`].

use domain::ProjectGitPolicy;
use serde::{Deserialize, Serialize};
use specta::Type;

/// One card-type base branch mapping.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardBaseBranchRuleDto {
    /// Card type key.
    pub card_type: String,
    /// Branch name for that card type.
    pub base_branch: String,
}

/// Git policy on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectGitPolicyDto {
    /// Default remote name.
    pub default_remote: String,
    /// Integration base branch.
    pub default_base_branch: String,
    /// Per card-type base branch overrides.
    pub card_base_branches: Vec<CardBaseBranchRuleDto>,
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
            card_base_branches: policy
                .card_base_branches()
                .iter()
                .map(|(card_type, base_branch)| CardBaseBranchRuleDto {
                    card_type: card_type.clone(),
                    base_branch: base_branch.clone(),
                })
                .collect(),
            branch_prefix: policy.branch_prefix().map(str::to_owned),
            branch_naming: policy.branch_naming_template().map(str::to_owned),
        }
    }
}
