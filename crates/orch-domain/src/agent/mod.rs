//! Agent bounded context.

mod agent_capability_profile;
mod agent_kind;
mod capabilities;
mod capability_source;
mod detected_agent;
mod error;
mod installed_agents_snapshot;

pub use agent_capability_profile::AgentCapabilityProfile;
pub use agent_kind::{AgentKind, AgentKindSlug};
pub use capabilities::AgentCapabilities;
pub use capability_source::CapabilitySource;
pub use detected_agent::DetectedAgent;
pub use error::AgentError;
pub use installed_agents_snapshot::InstalledAgentsSnapshot;
