//! Branch naming from policy template.

use crate::board::{CardId, CardType};
use crate::git::GitBranchName;
use crate::project::ProjectGitPolicy;
use crate::worktree::WorktreeError;

const DEFAULT_TEMPLATE: &str = r"{type}/{card_id}-{slug}";

/// Builds the feature branch name for a card using policy `branch_naming` or defaults.
#[allow(clippy::literal_string_with_formatting_args)]
pub fn format_card_branch_name(
    policy: &ProjectGitPolicy,
    card_type: CardType,
    card_id: &CardId,
    title_slug: &str,
) -> Result<GitBranchName, WorktreeError> {
    let template = policy.branch_naming_template().unwrap_or(DEFAULT_TEMPLATE);
    let slug = slugify(title_slug);
    let branch = template
        .replace("{type}", card_type.as_str())
        .replace("{card_id}", card_id.as_str())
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
