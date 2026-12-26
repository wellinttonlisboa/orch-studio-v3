//! Git worktree infrastructure adapters.

mod card_worktree_spec_schema;
mod cli_card_worktree_git;
mod cli_card_worktree_git_sync;
mod file_card_worktree_spec_repository;
mod file_worktree_metadata_repository;
mod git_ref_validation;
mod worktree_file_schema;
mod worktree_paths;

pub use cli_card_worktree_git::CliCardWorktreeGit;
pub use cli_card_worktree_git_sync::CliCardWorktreeGitSync;
pub use file_card_worktree_spec_repository::FileCardWorktreeSpecRepository;
pub use file_worktree_metadata_repository::FileWorktreeMetadataRepository;
pub use worktree_paths::{card_worktree_relative_path, resolve_worktree_directory};
