//! Project outbound adapters.

pub mod fs_project_initializer;
pub mod fs_workspace_inspector;
pub mod local_project_workspace;
pub mod persistence;

pub use fs_project_initializer::FsProjectInitializer;
pub use fs_workspace_inspector::FsWorkspaceInspector;
pub use local_project_workspace::LocalProjectWorkspace;
