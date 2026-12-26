//! Project outbound adapters.

pub mod cli_git_repository_cloner;
pub mod fs_additional_root_repository;
pub mod fs_orch_project_config_reader;
pub mod fs_orch_project_git_policy_writer;
pub mod fs_project_initializer;
pub mod fs_workspace_inspector;
pub mod local_project_workspace;
pub mod persistence;

pub use cli_git_repository_cloner::CliGitRepositoryCloner;
pub use fs_additional_root_repository::FsAdditionalRootRepository;
pub use fs_orch_project_config_reader::FsOrchProjectConfigReader;
pub use fs_orch_project_git_policy_writer::FsOrchProjectGitPolicyWriter;
pub use fs_project_initializer::FsProjectInitializer;
pub use fs_workspace_inspector::FsWorkspaceInspector;
pub use local_project_workspace::LocalProjectWorkspace;
