//! Worktree lifecycle use-case handlers.

pub mod answer_worktree_removal;
pub mod ask_remove_card_worktree;
pub mod change_card_base_branch;
pub mod create_card_worktree;
pub mod detect_merged_card_worktrees;
pub mod ensure_card_worktree_spec;
pub mod execute_assisted_exit;
pub mod get_card_worktree_spec;
pub mod get_card_worktree_status;
pub mod get_worktree_drift;
pub mod get_worktree_settings;
pub mod list_card_worktree_statuses;
pub mod list_worktree_removal_asks;
pub mod list_worktrees;
pub mod materialize_card_worktree;
pub mod plan_assisted_exit;
pub mod preview_change_card_base_branch;
pub mod provision_card_worktree;
pub mod remove_card_worktree;
pub mod save_worktree_settings;
pub mod sync_worktree_with_base;
