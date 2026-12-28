//! Outbound ports of the updates.

mod agent_releases;
mod agent_update_desk;
mod agent_update_runner;

pub use agent_releases::{AgentReleases, KnownRelease, ReleaseQuestion};
pub use agent_update_desk::AgentUpdateDesk;
pub use agent_update_runner::AgentUpdateRunner;
