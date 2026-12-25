//! Heuristic default base branch selection (layer 1 worktree policy).

const CANDIDATE_BASE_BRANCHES: &[&str] =
    &["develop", "development", "dev", "main", "master", "trunk"];

/// Picks a default base branch from `origin/HEAD` and known remote branch names.
#[must_use]
pub fn suggest_default_base_branch(
    origin_head_branch: Option<&str>,
    remote_branches: &[String],
    local_branches: &[String],
) -> Option<String> {
    if let Some(from_head) = origin_head_branch.map(str::trim).filter(|s| !s.is_empty()) {
        let short = from_head.strip_prefix("refs/heads/").unwrap_or(from_head);
        if branch_exists(short, remote_branches, local_branches) {
            return Some(short.to_owned());
        }
    }

    for candidate in CANDIDATE_BASE_BRANCHES {
        if branch_exists(candidate, remote_branches, local_branches) {
            return Some((*candidate).to_owned());
        }
    }
    None
}

fn branch_exists(name: &str, remote_branches: &[String], local_branches: &[String]) -> bool {
    remote_branches.iter().any(|b| b == name) || local_branches.iter().any(|b| b == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_origin_head_when_present() {
        let remote = vec!["main".to_owned(), "develop".to_owned()];
        let local = vec!["feature".to_owned()];
        assert_eq!(
            suggest_default_base_branch(Some("main"), &remote, &local).as_deref(),
            Some("main")
        );
    }

    #[test]
    fn falls_back_to_develop_pattern() {
        let remote = vec!["develop".to_owned()];
        let local = Vec::new();
        assert_eq!(suggest_default_base_branch(None, &remote, &local).as_deref(), Some("develop"));
    }
}
