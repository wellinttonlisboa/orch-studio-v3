//! Git worktree infrastructure adapters.

mod cli_card_worktree_git;
mod cli_card_worktree_git_sync;
mod clone_heavy_dirs;
mod fs_worktree_settings_repository;
mod git_new_copies;
mod git_ref_validation;
mod hide_worktrees;
mod sqlite_card_worktree_spec_repository;
mod sqlite_worktree_metadata_repository;
mod sqlite_worktree_removal_ask_repository;
mod stored_card_worktree_spec;
mod stored_worktree;
mod worktree_paths;

pub use cli_card_worktree_git::CliCardWorktreeGit;
pub use cli_card_worktree_git_sync::CliCardWorktreeGitSync;
pub use clone_heavy_dirs::CloneHeavyDirs;
pub use fs_worktree_settings_repository::FsWorktreeSettingsRepository;
pub use git_new_copies::GitNewCopies;
pub(crate) use git_new_copies::mark_new_copy;
pub(crate) use git_ref_validation::validate_remote_name;
pub(crate) use hide_worktrees::{WORKTREES, hide_worktrees};
pub use sqlite_card_worktree_spec_repository::SqliteCardWorktreeSpecRepository;
pub use sqlite_worktree_metadata_repository::SqliteWorktreeMetadataRepository;
pub use sqlite_worktree_removal_ask_repository::SqliteWorktreeRemovalAskRepository;
pub use worktree_paths::{card_worktree_relative_path, resolve_worktree_directory};
