//! Worktree outbound ports.

mod card_worktree_clone;
mod card_worktree_git;
mod card_worktree_git_sync;
mod card_worktree_spec_repository;
mod worktree_metadata_repository;
mod worktree_removal_ask_repository;
mod worktree_settings_repository;

pub use card_worktree_clone::CardWorktreeClone;
pub use card_worktree_git::CardWorktreeGit;
pub use card_worktree_git_sync::CardWorktreeGitSync;
pub use card_worktree_spec_repository::CardWorktreeSpecRepository;
pub use worktree_metadata_repository::WorktreeMetadataRepository;
pub use worktree_removal_ask_repository::WorktreeRemovalAskRepository;
pub use worktree_settings_repository::WorktreeSettingsRepository;
