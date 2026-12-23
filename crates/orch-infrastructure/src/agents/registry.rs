//! Agent registry implementations.

use orch_application::ports::{AgentProvider, AgentRegistry};

use super::providers::all_adapters;

/// Holds a static list of providers supplied at construction time.
pub struct StaticAgentRegistry {
    providers: Vec<Box<dyn AgentProvider>>,
}

impl StaticAgentRegistry {
    /// Builds the default registry with all built-in agent adapters.
    #[must_use]
    pub fn with_builtin_adapters() -> Self {
        Self { providers: all_adapters() }
    }

    /// Wraps an explicit provider list (useful in tests).
    #[must_use]
    pub fn new(providers: Vec<Box<dyn AgentProvider>>) -> Self {
        Self { providers }
    }
}

impl AgentRegistry for StaticAgentRegistry {
    fn providers(&self) -> &[Box<dyn AgentProvider>] {
        &self.providers
    }
}

/// Type alias for the default composite registry used at runtime.
pub type CompositeAgentRegistry = StaticAgentRegistry;
