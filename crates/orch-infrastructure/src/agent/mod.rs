//! Agent outbound adapters.

pub mod adapters;
mod binary_identity;
mod capability_probe_cache;
mod capability_prober;
mod detection_services;
pub(crate) mod detector;
mod installed_agents_snapshot_store;
mod registry;
pub mod search_path;

pub use capability_probe_cache::CapabilityProbeCache;
pub use detection_services::DetectionServices;
pub use installed_agents_snapshot_store::CachedInstalledAgentsStore;
pub use registry::BuiltinAgentRegistry;
pub use search_path::SearchPathResolver;
