//! Project outbound ports.

mod additional_root_repository;
mod git_repository_cloner;
mod orch_project_config_reader;
mod orch_project_git_policy_writer;
mod project_initializer;
mod project_repository;
mod project_workspace;
mod workspace_inspector;

pub use additional_root_repository::AdditionalRootRepository;
pub use git_repository_cloner::GitRepositoryCloner;
pub use orch_project_config_reader::{OrchProjectConfigReader, OrchProjectConfigSnapshot};
pub use orch_project_git_policy_writer::OrchProjectGitPolicyWriter;
pub use project_initializer::{ProjectInitBootstrap, ProjectInitializer};
pub use project_repository::ProjectRepository;
pub use project_workspace::ProjectWorkspace;
pub use workspace_inspector::WorkspaceInspector;
