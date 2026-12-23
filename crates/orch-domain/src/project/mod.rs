//! Project bounded context.

#[path = "project.rs"]
mod aggregate;
mod detected_stack;
mod display_name;
mod error;
mod init_project_request;
mod project_analysis;
mod project_id;
mod project_init_result;
mod project_path;

pub use aggregate::Project;
pub use detected_stack::DetectedStack;
pub use display_name::DisplayName;
pub use error::ProjectError;
pub use init_project_request::InitProjectRequest;
pub use project_analysis::ProjectAnalysis;
pub use project_id::ProjectId;
pub use project_init_result::ProjectInitResult;
pub use project_path::ProjectPath;
