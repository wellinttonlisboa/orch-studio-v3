//! Merge request adapters.

mod cli_branch_git;
mod cli_folder_changes;
mod gitlab;
mod person_git;

pub use cli_branch_git::CliBranchGit;
pub use cli_folder_changes::CliFolderChanges;
pub use gitlab::{GitLab, Glab};
