//! Git outbound adapters.

mod cli_git_identity;
mod cli_git_repository;
mod cli_git_workspace_inspector;

pub use cli_git_identity::CliGitIdentity;
pub use cli_git_repository::CliGitRepository;
pub use cli_git_workspace_inspector::CliGitWorkspaceInspector;
