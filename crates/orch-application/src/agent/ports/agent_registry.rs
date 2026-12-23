//! [`AgentRegistry`] outbound port.

use super::agent_provider::AgentProvider;

/// Registry of all agent adapters.
pub trait AgentRegistry: Send + Sync {
    /// Every registered provider.
    fn providers(&self) -> &[Box<dyn AgentProvider>];
}
