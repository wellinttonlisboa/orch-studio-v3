//! Project bounded context.

#[path = "project.rs"]
mod aggregate;
mod detected_stack;
mod display_name;
mod error;
mod github_repo_ref;
mod init_project_request;
mod orch_hub_label;
mod orch_workspace_layout;
mod project_analysis;
mod project_catalog_fields;
mod project_git_policy;
mod project_health_status;
mod project_hub_entry;
mod project_hub_entry_parts;
mod project_hub_operational_counts;
mod project_id;
mod project_init_result;
mod project_kind;
mod project_path;
mod spec_kit_presence;
mod update_project_git_policy;
mod workspace_path;

pub use aggregate::Project;
pub use detected_stack::DetectedStack;
pub use display_name::DisplayName;
pub use error::ProjectError;
pub use github_repo_ref::GitHubRepoRef;
pub use init_project_request::InitProjectRequest;
pub use orch_hub_label::OrchHubLabel;
pub use orch_workspace_layout::{ConstitutionSource, OrchWorkspaceLayout};
pub use project_analysis::ProjectAnalysis;
pub use project_catalog_fields::ProjectCatalogFields;
pub use project_git_policy::ProjectGitPolicy;
pub use project_health_status::ProjectHealthStatus;
pub use project_hub_entry::ProjectHubEntry;
pub use project_hub_entry_parts::ProjectHubEntryParts;
pub use project_hub_operational_counts::ProjectHubOperationalCounts;
pub use project_id::ProjectId;
pub use project_init_result::ProjectInitResult;
pub use project_kind::ProjectKind;
pub use project_path::ProjectPath;
pub use spec_kit_presence::SpecKitPresence;
pub use update_project_git_policy::UpdateProjectGitPolicy;
pub use workspace_path::WorkspacePath;
