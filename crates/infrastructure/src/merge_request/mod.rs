//! Merge request adapters.

mod cli_branch_git;
mod gitlab;

pub use cli_branch_git::CliBranchGit;
pub use gitlab::{GitLab, Glab};
