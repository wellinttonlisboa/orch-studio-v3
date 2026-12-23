//! Agent bounded context.

mod agent_kind;
mod capabilities;
mod detected_agent;
mod error;

pub use agent_kind::{AgentKind, AgentKindSlug};
pub use capabilities::AgentCapabilities;
pub use detected_agent::DetectedAgent;
pub use error::AgentError;
