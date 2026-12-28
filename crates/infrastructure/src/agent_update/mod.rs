//! Newest versions of the agent CLIs, and the commands that install them.

mod in_memory_agent_update_desk;
mod process_agent_update_runner;
mod published_agent_releases;

pub use in_memory_agent_update_desk::InMemoryAgentUpdateDesk;
pub use process_agent_update_runner::ProcessAgentUpdateRunner;
pub use published_agent_releases::PublishedAgentReleases;
