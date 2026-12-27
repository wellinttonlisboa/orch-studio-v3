use application::project::use_cases::git_choices::GetGitChoicesOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::project_git_policy_dto::ProjectGitPolicyDto;

/// What was chosen about Git. A missing choice follows the next level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct GitChoicesDto {
    /// Remote of the branches.
    pub remote: Option<String>,
    /// Branch where the work begins and ends.
    pub base_branch: Option<String>,
    /// Goes before the name of each branch.
    pub branch_prefix: Option<String>,
    /// Shape of the name of a branch, with `{type}`, `{card_id}`, and `{slug}`.
    pub branch_naming: Option<String>,
}

/// Choices of a level, and what rules in a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct GitSettingsDto {
    /// What was chosen there.
    pub own: GitChoicesDto,
    /// Only for a project.
    pub in_effect: Option<ProjectGitPolicyDto>,
    /// Name of a branch with these choices. Only for a project.
    pub example_branch: Option<String>,
}

impl From<GetGitChoicesOutput> for GitSettingsDto {
    fn from(value: GetGitChoicesOutput) -> Self {
        let (in_effect, example_branch) =
            value.in_effect.map(|own| (own.policy.into(), own.example_branch)).unzip();
        Self {
            own: GitChoicesDto {
                remote: value.own.remote,
                base_branch: value.own.base_branch,
                branch_prefix: value.own.branch_prefix,
                branch_naming: value.own.branch_naming,
            },
            in_effect,
            example_branch,
        }
    }
}
