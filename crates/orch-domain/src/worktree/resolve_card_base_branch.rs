//! Layer-1 base branch resolution from project git policy.

use crate::board::CardType;
use crate::git::GitBranchName;
use crate::project::ProjectGitPolicy;

/// Resolves the integration base branch for a card type using policy overrides.
pub fn resolve_card_base_branch(
    policy: &ProjectGitPolicy,
    card_type: CardType,
    explicit_override: Option<&GitBranchName>,
) -> Result<(GitBranchName, bool), crate::git::GitError> {
    if let Some(branch) = explicit_override {
        return Ok((branch.clone(), false));
    }
    let type_token = card_type.as_str();
    for (kind, branch_name) in policy.card_base_branches() {
        if kind == type_token {
            return GitBranchName::new(branch_name.clone()).map(|b| (b, true));
        }
    }
    GitBranchName::new(policy.default_base_branch()).map(|b| (b, true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::ProjectGitPolicy;

    fn sample_policy() -> ProjectGitPolicy {
        ProjectGitPolicy::new(
            "origin",
            "develop",
            vec![
                ("hotfix".to_owned(), "main".to_owned()),
                ("feature".to_owned(), "develop".to_owned()),
                ("bug".to_owned(), "develop".to_owned()),
            ],
            Some("feat/".to_owned()),
            Some("{type}/{card_id}-{slug}".to_owned()),
        )
        .expect("policy")
    }

    #[test]
    fn hotfix_inherits_main_from_policy() {
        let policy = sample_policy();
        let (branch, from_policy) =
            resolve_card_base_branch(&policy, CardType::Hotfix, None).expect("resolve");
        assert_eq!(branch.as_str(), "main");
        assert!(from_policy);
    }

    #[test]
    fn feature_inherits_develop() {
        let policy = sample_policy();
        let (branch, _) =
            resolve_card_base_branch(&policy, CardType::Feature, None).expect("resolve");
        assert_eq!(branch.as_str(), "develop");
    }

    #[test]
    fn explicit_override_wins() {
        let policy = sample_policy();
        let override_branch = GitBranchName::new("release/1.2").expect("branch");
        let (branch, from_policy) =
            resolve_card_base_branch(&policy, CardType::Feature, Some(&override_branch))
                .expect("resolve");
        assert_eq!(branch.as_str(), "release/1.2");
        assert!(!from_policy);
    }
}
