//! Base branch of a card.

use crate::git::{GitBranchName, GitError};
use crate::project::ProjectGitPolicy;

/// The branch someone chose for the card, or the one of the project. Tells whether the project
/// decided.
pub fn resolve_card_base_branch(
    policy: &ProjectGitPolicy,
    explicit_override: Option<&GitBranchName>,
) -> Result<(GitBranchName, bool), GitError> {
    explicit_override.map_or_else(
        || GitBranchName::new(policy.default_base_branch()).map(|branch| (branch, true)),
        |branch| Ok((branch.clone(), false)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_begins_where_the_project_says_unless_someone_chose() {
        let policy = ProjectGitPolicy::new("origin", "develop", None, None).expect("policy");
        let (branch, from_policy) = resolve_card_base_branch(&policy, None).expect("resolve");
        assert_eq!((branch.as_str(), from_policy), ("develop", true));
        let chosen = GitBranchName::new("release/1.2").expect("branch");
        let (branch, from_policy) =
            resolve_card_base_branch(&policy, Some(&chosen)).expect("resolve");
        assert_eq!((branch.as_str(), from_policy), ("release/1.2", false));
    }
}
