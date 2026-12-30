//! Workspaces that group projects on this machine.

mod workspace;
mod workspace_error;
mod workspace_id;
mod workspace_name;

pub use workspace::Workspace;
pub use workspace_error::WorkspaceError;
pub use workspace_id::WorkspaceId;
pub use workspace_name::WorkspaceName;
