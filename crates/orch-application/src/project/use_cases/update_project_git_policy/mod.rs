//! Update `.orch-v3/project.toml` git policy.

mod handler;
mod output;
mod query;

pub use handler::UpdateProjectGitPolicyHandler;
pub use output::UpdateProjectGitPolicyOutput;
pub use query::UpdateProjectGitPolicyQuery;
