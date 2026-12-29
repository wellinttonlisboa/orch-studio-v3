//! Project outbound adapters.

pub mod cli_git_repository_cloner;
pub mod file_git_choices_repository;
mod file_new_project_defaults_store;
pub mod fs_additional_root_repository;
pub mod fs_project_config_reader;
pub mod fs_project_initializer;
pub mod fs_workspace_inspector;
pub mod local_project_workspace;
mod move_team_settings;
#[cfg(test)]
mod move_team_settings_test;
pub mod persistence;
mod project_files;
mod project_parts;
mod sqlite_trusted_commands;

pub use cli_git_repository_cloner::CliGitRepositoryCloner;
pub use file_git_choices_repository::FileGitChoicesRepository;
pub use file_new_project_defaults_store::FileNewProjectDefaultsStore;
pub use fs_additional_root_repository::FsAdditionalRootRepository;
pub use fs_project_config_reader::FsProjectConfigReader;
pub use fs_project_initializer::FsProjectInitializer;
pub use fs_workspace_inspector::FsWorkspaceInspector;
pub use local_project_workspace::LocalProjectWorkspace;
pub use move_team_settings::move_team_settings;
pub use project_files::ProjectFiles;
pub(crate) use project_parts::project_parts;
pub use sqlite_trusted_commands::SqliteTrustedCommands;
