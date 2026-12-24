//! Project bounded context.

#[path = "project.rs"]
mod aggregate;
mod detected_stack;
mod display_name;
mod error;
mod github_repo_ref;
mod init_project_request;
mod project_analysis;
mod project_catalog_fields;
mod project_health_status;
mod project_id;
mod project_init_result;
mod project_kind;
mod project_path;
mod workspace_path;

pub use aggregate::Project;
pub use detected_stack::DetectedStack;
pub use display_name::DisplayName;
pub use error::ProjectError;
pub use github_repo_ref::GitHubRepoRef;
pub use init_project_request::InitProjectRequest;
pub use project_analysis::ProjectAnalysis;
pub use project_catalog_fields::ProjectCatalogFields;
pub use project_health_status::ProjectHealthStatus;
pub use project_id::ProjectId;
pub use project_init_result::ProjectInitResult;
pub use project_kind::ProjectKind;
pub use project_path::ProjectPath;
pub use workspace_path::WorkspacePath;
