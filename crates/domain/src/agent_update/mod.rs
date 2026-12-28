//! New versions of the agent CLIs, and how each installation gets them.

mod agent_distribution;
mod agent_installer;
mod agent_update_command;
mod agent_version;
mod asked_update;
mod latest_version_source;

pub use agent_distribution::{AgentDistribution, OwnUpdater};
pub use agent_installer::AgentInstaller;
pub use agent_update_command::AgentUpdateCommand;
pub use agent_version::{VersionStanding, version_in};
pub use asked_update::{AgentUpdate, AgentUpdateFailure, AgentUpdateState};
pub use latest_version_source::LatestVersionSource;
