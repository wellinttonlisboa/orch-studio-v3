//! Application slice.
mod agent_hook_installer;
mod agent_provider;
mod agent_registry;
mod agent_rule_synchronizer;
mod agent_telemetry_parser;
mod canonical_rules_loader;
mod installed_agents_store;

pub use agent_hook_installer::AgentHookInstaller;
pub use agent_provider::AgentProvider;
pub use agent_registry::AgentRegistry;
pub use agent_rule_synchronizer::AgentRuleSynchronizer;
pub use agent_telemetry_parser::AgentTelemetryParser;
pub use canonical_rules_loader::CanonicalRulesLoader;
pub use installed_agents_store::InstalledAgentsStore;
