//! Git worktree infrastructure adapters.

mod cli_card_worktree_git;
mod file_worktree_metadata_repository;
mod worktree_file_schema;
mod worktree_paths;

pub use cli_card_worktree_git::CliCardWorktreeGit;
pub use file_worktree_metadata_repository::FileWorktreeMetadataRepository;
pub use worktree_paths::{card_worktree_relative_path, resolve_worktree_directory};
