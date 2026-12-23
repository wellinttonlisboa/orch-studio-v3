//! Project bounded context.

#[path = "project.rs"]
mod aggregate;
mod display_name;
mod error;
mod project_id;
mod project_path;

pub use aggregate::Project;
pub use display_name::DisplayName;
pub use error::ProjectError;
pub use project_id::ProjectId;
pub use project_path::ProjectPath;
