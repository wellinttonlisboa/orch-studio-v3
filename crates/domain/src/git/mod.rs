//! Git workspace status and commit rules.

mod commit_message;
mod error;
mod git_branch_catalog;
mod git_branch_name;
mod git_changed_file;
mod git_file_change_kind;
mod git_status;
mod git_workspace_inspection;
mod git_workspace_inspection_parts;
mod suggest_base_branch;

pub use commit_message::CommitMessage;
pub use error::GitError;
pub use git_branch_catalog::GitBranchCatalog;
pub use git_branch_name::GitBranchName;
pub use git_changed_file::GitChangedFile;
pub use git_file_change_kind::GitFileChangeKind;
pub use git_status::GitStatus;
pub use git_workspace_inspection::GitWorkspaceInspection;
pub use git_workspace_inspection_parts::GitWorkspaceInspectionParts;
pub use suggest_base_branch::suggest_default_base_branch;
