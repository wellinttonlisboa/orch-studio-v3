//! Branch naming from policy template.

use crate::board::{CardHumanId, CardId};
use crate::git::GitBranchName;
use crate::project::ProjectGitPolicy;
use crate::worktree::WorktreeError;

const DEFAULT_TEMPLATE: &str = r"card/{human_id}-{slug}";

/// Builds the feature branch name for a card using policy `branch_naming` or defaults.
#[allow(clippy::literal_string_with_formatting_args)]
pub fn format_card_branch_name(
    policy: &ProjectGitPolicy,
    card_id: &CardId,
    title_slug: &str,
) -> Result<GitBranchName, WorktreeError> {
    format_card_branch_name_with_human(policy, card_id, None, title_slug)
}

/// Same as [`format_card_branch_name`], with the short display id when the card has one.
#[allow(clippy::literal_string_with_formatting_args)]
pub fn format_card_branch_name_with_human(
    policy: &ProjectGitPolicy,
    card_id: &CardId,
    human_id: Option<&CardHumanId>,
    title_slug: &str,
) -> Result<GitBranchName, WorktreeError> {
    let template = policy.branch_naming_template().unwrap_or(DEFAULT_TEMPLATE);
    let slug = slugify(title_slug);
    let human = human_id.map_or_else(|| card_id.as_str().to_owned(), CardHumanId::slug);
    let branch = template
        .replace("{card_id}", card_id.as_str())
        .replace("{human_id}", &human)
        .replace("{slug}", &slug);
    let prefix = policy.branch_prefix().unwrap_or("");
    let full = if prefix.is_empty() { branch } else { format!("{prefix}{branch}") };
    GitBranchName::new(&full).map_err(|_| WorktreeError::InvalidBranch(full))
}

fn slugify(raw: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in raw.trim().to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        out.push_str("card");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::format_card_branch_name_with_human;
    use crate::board::{CardHumanId, CardId};
    use crate::project::ProjectGitPolicy;

    #[test]
    fn uses_the_short_id_and_the_slug() {
        let policy = ProjectGitPolicy::new("origin", "main", None, None).expect("policy");
        let card = CardId::new("card-1").expect("id");
        let human = CardHumanId::new("SP-131").expect("human");
        let branch =
            format_card_branch_name_with_human(&policy, &card, Some(&human), "Pix retries")
                .expect("branch");
        assert_eq!(branch.as_str(), "card/sp-131-pix-retries");
    }
}
