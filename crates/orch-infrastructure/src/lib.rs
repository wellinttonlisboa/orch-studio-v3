//! Infrastructure adapters implementing application ports.

mod agents;
mod composition;
mod projects;

pub use agents::{CompositeAgentRegistry, StaticAgentRegistry};
pub use composition::OrchRuntime;
pub use projects::FileProjectRepository;
