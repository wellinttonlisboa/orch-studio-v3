//! Agent outbound adapters.

pub mod adapters;
mod binary_identity;
pub mod canonical_rules;
mod capability_probe_cache;
mod capability_prober;
mod detection_services;
pub(crate) mod detector;
pub(crate) mod headless;
pub mod hook_install;
mod installed_agents_snapshot_store;
mod registry;
mod rule_sync;
pub mod search_path;
mod telemetry;

pub use capability_probe_cache::CapabilityProbeCache;
pub use detection_services::DetectionServices;
pub use headless::{AgentCommand, AgentCommands, HeadlessInvocation, InstalledAgentCommands};
pub use installed_agents_snapshot_store::CachedInstalledAgentsStore;
pub use registry::BuiltinAgentRegistry;
pub use search_path::SearchPathResolver;
