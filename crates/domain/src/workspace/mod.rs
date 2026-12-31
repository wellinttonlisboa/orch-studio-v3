//! Workspaces that group projects on this machine.

mod workspace_error;
mod workspace_group;
mod workspace_id;
mod workspace_name;

pub use workspace_error::WorkspaceError;
pub use workspace_group::Workspace;
pub use workspace_id::WorkspaceId;
pub use workspace_name::WorkspaceName;
