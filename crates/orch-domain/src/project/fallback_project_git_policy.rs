//! Default git policy when `.orch-v3/project.toml` has no `[git]` section.

use super::error::ProjectError;
use super::project_git_policy::ProjectGitPolicy;
use crate::git::GitWorkspaceInspection;

/// Builds layer-1 policy from repository inspection when project.toml omits git config.
pub fn fallback_project_git_policy(
    inspection: &GitWorkspaceInspection,
) -> Result<ProjectGitPolicy, ProjectError> {
    let remote = inspection.default_remote().unwrap_or("origin");
    let default_base = inspection
        .suggested_default_base_branch()
        .or_else(|| inspection.current_branch())
        .or_else(|| inspection.local_branches().first().map(String::as_str))
        .unwrap_or("main");

    let has_develop = branch_known(inspection, "develop");
    let has_main = branch_known(inspection, "main");

    let mut card_base_branches = Vec::new();
    if has_develop {
        card_base_branches.push(("feature".to_owned(), "develop".to_owned()));
        card_base_branches.push(("bug".to_owned(), "develop".to_owned()));
        card_base_branches.push(("fix".to_owned(), "develop".to_owned()));
    }
    let hotfix_base = if has_main { "main" } else { default_base };
    card_base_branches.push(("hotfix".to_owned(), hotfix_base.to_owned()));

    ProjectGitPolicy::new(remote, default_base, card_base_branches, None, None)
}

fn branch_known(inspection: &GitWorkspaceInspection, name: &str) -> bool {
    inspection.local_branches().iter().any(|b| b == name)
        || inspection.remote_branches().iter().any(|b| b == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::GitWorkspaceInspectionParts;

    #[test]
    fn hotfix_targets_main_when_present() {
        let inspection = GitWorkspaceInspection::assemble(GitWorkspaceInspectionParts {
            has_git: true,
            current_branch: Some("develop".to_owned()),
            dirty_change_count: 0,
            worktree_count: 1,
            default_remote: Some("origin".to_owned()),
            local_branches: vec!["develop".to_owned(), "main".to_owned()],
            remote_branches: vec!["develop".to_owned(), "main".to_owned()],
            suggested_default_base_branch: Some("develop".to_owned()),
        });
        let policy = fallback_project_git_policy(&inspection).expect("policy");
        assert_eq!(policy.default_base_branch(), "develop");
        assert!(
            policy
                .card_base_branches()
                .iter()
                .any(|(kind, branch)| kind == "hotfix" && branch == "main")
        );
    }
}
