//! [`UpdateProjectGitPolicyRequestDto`].

use serde::{Deserialize, Serialize};
use specta::Type;

/// Git policy update body for `.orch-v3/project.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UpdateProjectGitPolicyRequestDto {
    /// Default remote name.
    pub default_remote: String,
    /// Integration base branch.
    pub default_base_branch: String,
    /// Per card-type base branch overrides.
    pub card_base_branches: Vec<CardBaseBranchRuleDto>,
    /// Optional branch prefix (e.g. `feat/`).
    pub branch_prefix: Option<String>,
    /// Optional branch naming template.
    pub branch_naming: Option<String>,
}

/// One card-type base branch mapping.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardBaseBranchRuleDto {
    /// Card type key (`feat`, `fix`, …).
    pub card_type: String,
    /// Branch name for that card type.
    pub base_branch: String,
}
