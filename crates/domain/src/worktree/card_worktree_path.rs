//! Folder of a card worktree under `.code/worktrees/`.

use crate::board::CardHumanId;
use crate::board::CardId;

/// Relative path of a new card worktree: `.code/worktrees/card-<short-id>`.
#[must_use]
pub fn card_worktree_relative_path(human_id: &CardHumanId) -> String {
    format!(".code/worktrees/card-{}", human_id.slug())
}

/// Path used by cards created before short ids, kept so existing folders stay put.
#[must_use]
pub fn legacy_card_worktree_relative_path(card_id: &CardId) -> String {
    format!(".code/worktrees/{}", card_id.as_str())
}

#[cfg(test)]
mod tests {
    use super::card_worktree_relative_path;
    use crate::board::CardHumanId;

    #[test]
    fn uses_the_short_id() {
        let id = CardHumanId::new("SP-131").expect("id");
        assert_eq!(card_worktree_relative_path(&id), ".code/worktrees/card-sp-131");
    }
}
