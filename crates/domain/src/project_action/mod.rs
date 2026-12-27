//! Commands of a project that a person runs with one click.

mod action_icon;
mod action_owner;
mod aggregate;
mod error;
mod project_action_id;

pub use action_icon::ActionIcon;
pub use action_owner::ActionOwner;
pub use aggregate::{ProjectAction, ProjectActionParams};
pub use error::ProjectActionError;
pub use project_action_id::ProjectActionId;
