//! Application slice.
mod agent_provider;
mod agent_registry;
mod installed_agents_store;

pub use agent_provider::AgentProvider;
pub use agent_registry::AgentRegistry;
pub use installed_agents_store::InstalledAgentsStore;
