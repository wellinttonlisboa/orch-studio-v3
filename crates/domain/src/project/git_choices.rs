//! [`GitChoices`].

use super::error::ProjectError;
use super::project_git_policy::ProjectGitPolicy;
use crate::git::{GitBranchName, GitWorkspaceInspection};

/// What was chosen about Git, for a project or for every project. What is missing follows the next
/// level.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GitChoices {
    /// Remote of the branches.
    pub remote: Option<String>,
    /// Branch where the work begins and ends.
    pub base_branch: Option<String>,
    /// Another base for some types of card.
    pub card_base_branches: Vec<(String, String)>,
    /// Goes before the name of each branch.
    pub branch_prefix: Option<String>,
    /// Shape of the name of a branch, with `{type}`, `{card_id}`, and `{slug}`.
    pub branch_naming: Option<String>,
}

fn written(value: Option<String>) -> Option<String> {
    value.map(|own| own.trim().to_owned()).filter(|own| !own.is_empty())
}

impl GitChoices {
    /// The choices that can work. A blank one is no choice.
    pub fn checked(self) -> Result<Self, ProjectError> {
        let own = Self {
            remote: written(self.remote),
            base_branch: written(self.base_branch),
            card_base_branches: self.card_base_branches,
            branch_prefix: written(self.branch_prefix),
            branch_naming: written(self.branch_naming),
        };
        let invalid = |field: &str| ProjectError::InvalidGitPolicy(field.to_owned());
        let can_be = |name: &str| GitBranchName::new(name).is_ok();
        if own.remote.as_ref().is_some_and(|remote| remote.contains(char::is_whitespace)) {
            return Err(invalid("remote"));
        }
        if own.base_branch.as_ref().is_some_and(|branch| !can_be(branch)) {
            return Err(invalid("base_branch"));
        }
        if own.branch_prefix.as_ref().is_some_and(|prefix| !can_be(&format!("{prefix}x"))) {
            return Err(invalid("branch_prefix"));
        }
        // Two cards of the same title must not fall in the same branch.
        if own.branch_naming.as_ref().is_some_and(|name| {
            let filled = name.replace("{type}", "x").replace("{card_id}", "x");
            !can_be(&filled.replace("{slug}", "x")) || !name.contains("{card_id}")
        }) {
            return Err(invalid("branch_naming"));
        }
        Ok(own)
    }
}

/// What rules in a project: its own choices, then the general ones, then what the repository shows.
pub fn resolve_git_policy(
    project: &GitChoices,
    general: &GitChoices,
    repository: &GitWorkspaceInspection,
) -> Result<ProjectGitPolicy, ProjectError> {
    let has = |name: &str| {
        let mut all = repository.local_branches().iter().chain(repository.remote_branches());
        all.any(|branch| branch == name)
    };
    let pick = |own: &Option<String>, below: &Option<String>| own.clone().or_else(|| below.clone());
    // A general base only helps where it exists.
    let general_base = general.base_branch.clone().filter(|branch| has(branch));
    let chosen = project.base_branch.clone().or(general_base);
    let found = || {
        repository
            .suggested_default_base_branch()
            .or_else(|| repository.current_branch())
            .or_else(|| repository.local_branches().first().map(String::as_str))
            .unwrap_or("main")
            .to_owned()
    };
    let mut card_bases = project.card_base_branches.clone();
    if chosen.is_none() && card_bases.is_empty() {
        if has("develop") {
            for kind in ["feature", "bug"] {
                card_bases.push((kind.to_owned(), "develop".to_owned()));
            }
        }
        if has("main") {
            card_bases.push(("hotfix".to_owned(), "main".to_owned()));
        }
    }
    ProjectGitPolicy::new(
        pick(&project.remote, &general.remote)
            .or_else(|| repository.default_remote().map(str::to_owned))
            .unwrap_or_else(|| "origin".to_owned()),
        chosen.unwrap_or_else(found),
        card_bases,
        pick(&project.branch_prefix, &general.branch_prefix),
        pick(&project.branch_naming, &general.branch_naming),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::GitWorkspaceInspectionParts;

    fn repository(branches: &[&str]) -> GitWorkspaceInspection {
        let branches: Vec<String> = branches.iter().map(|own| (*own).to_owned()).collect();
        GitWorkspaceInspection::assemble(GitWorkspaceInspectionParts {
            has_git: true,
            current_branch: Some(branches[0].clone()),
            dirty_change_count: 0,
            worktree_count: 1,
            default_remote: Some("upstream".to_owned()),
            suggested_default_base_branch: Some(branches[0].clone()),
            local_branches: branches,
            remote_branches: Vec::new(),
        })
    }

    fn base(name: &str) -> GitChoices {
        GitChoices { base_branch: Some(name.to_owned()), ..GitChoices::default() }
    }

    #[test]
    fn a_project_follows_the_general_choices_until_it_has_its_own() {
        let repository = repository(&["main", "release"]);
        let general = GitChoices {
            branch_prefix: Some("team/".to_owned()),
            remote: Some("fork".to_owned()),
            ..base("release")
        };
        let own = GitChoices { remote: Some("origin".to_owned()), ..GitChoices::default() };
        let policy = resolve_git_policy(&own, &general, &repository).expect("policy");
        assert_eq!(policy.default_remote(), "origin");
        assert_eq!(policy.default_base_branch(), "release");
        assert_eq!(policy.branch_prefix(), Some("team/"));
        let policy = resolve_git_policy(&base("main"), &general, &repository).expect("policy");
        assert_eq!(policy.default_base_branch(), "main");
    }

    #[test]
    fn without_a_choice_the_repository_tells() {
        let repository = repository(&["develop", "main"]);
        let none = GitChoices::default();
        // The general one is not a branch of this repository.
        let policy = resolve_git_policy(&none, &base("trunk"), &repository).expect("policy");
        assert_eq!(policy.default_remote(), "upstream");
        assert_eq!(policy.default_base_branch(), "develop");
        let hotfix = ("hotfix".to_owned(), "main".to_owned());
        assert!(policy.card_base_branches().contains(&hotfix));
        // One that was chosen is for every type of card.
        let policy = resolve_git_policy(&base("main"), &none, &repository).expect("policy");
        assert!(policy.card_base_branches().is_empty());
    }

    #[test]
    fn choices_that_cannot_work_are_refused_and_blank_ones_are_none() {
        let with = |prefix: &str, naming: &str| {
            let (branch_prefix, branch_naming) = (Some(prefix.to_owned()), Some(naming.to_owned()));
            GitChoices { branch_prefix, branch_naming, ..GitChoices::default() }.checked()
        };
        assert_eq!(with(" ", ""), Ok(GitChoices::default()));
        assert!(with("feat/", "{type}/{card_id}-{slug}").is_ok());
        assert!(with("a b/", "").is_err());
        assert!(with("", "{slug}").is_err());
        assert!(base("a..b").checked().is_err());
    }
}
