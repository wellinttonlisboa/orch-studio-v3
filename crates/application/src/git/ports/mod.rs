//! Git outbound ports.

mod git_identity;
mod git_repository;
mod git_workspace_inspector;

pub use git_identity::GitIdentity;
pub use git_repository::GitRepository;
pub use git_workspace_inspector::GitWorkspaceInspector;
