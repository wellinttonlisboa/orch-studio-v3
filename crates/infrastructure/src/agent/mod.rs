//! Agent outbound adapters.

pub mod adapters;
mod binary_identity;
pub mod canonical_rules;
mod capability_probe_cache;
mod capability_prober;
mod detection_services;
pub(crate) mod detector;
pub(crate) mod dialogue;
pub(crate) mod headless;
pub mod hook_install;
mod installed_agents_snapshot_store;
pub(crate) mod output;
mod registry;
mod rule_sync;
pub mod search_path;

pub use capability_probe_cache::CapabilityProbeCache;
pub use detection_services::DetectionServices;
pub use dialogue::{AgentDialogue, ClaudeCodeDialogue, Heard, Monologue, WorkEnd};
pub use headless::{
    AgentCommand, AgentCommands, HeadlessInvocation, InstalledAgentCommands, RunFiles,
};
pub use installed_agents_snapshot_store::CachedInstalledAgentsStore;
pub use output::{AgentOutputReader, ClaudeCodeReader, PlainTextReader, ToolNames};
pub use registry::BuiltinAgentRegistry;
pub use search_path::SearchPathResolver;
