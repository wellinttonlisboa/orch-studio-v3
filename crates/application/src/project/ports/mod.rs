//! Project outbound ports.

mod additional_root_repository;
mod git_choices_repository;
mod git_repository_cloner;
mod new_project_defaults_store;
mod project_config_reader;
mod project_initializer;
mod project_repairer;
mod project_repository;
mod project_workspace;
mod trusted_commands;
mod workspace_inspector;

pub use additional_root_repository::AdditionalRootRepository;
pub use git_choices_repository::GitChoicesRepository;
pub use git_repository_cloner::GitRepositoryCloner;
pub use new_project_defaults_store::NewProjectDefaultsStore;
pub use project_config_reader::{BrokenConfig, ProjectConfigReader, ProjectConfigSnapshot};
pub use project_initializer::{ProjectInitBootstrap, ProjectInitializer};
pub use project_repairer::ProjectRepairer;
pub use project_repository::ProjectRepository;
pub use project_workspace::ProjectWorkspace;
pub use trusted_commands::TrustedCommands;
pub use workspace_inspector::WorkspaceInspector;
