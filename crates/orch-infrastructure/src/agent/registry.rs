//! Built-in agent registry.

use orch_application::agent::ports::{AgentProvider, AgentRegistry};

use super::adapters::{
    ClaudeCodeAdapter, CodexCliAdapter, CursorCliAdapter, GeminiCliAdapter, GenericAdapter,
    KiroAdapter, OpenCodeAdapter,
};

/// Registry wiring all first-party CLI adapters.
pub struct BuiltinAgentRegistry {
    providers: Vec<Box<dyn AgentProvider>>,
}

impl BuiltinAgentRegistry {
    /// Constructs the default adapter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            providers: vec![
                Box::new(ClaudeCodeAdapter::default()),
                Box::new(CodexCliAdapter::default()),
                Box::new(CursorCliAdapter::default()),
                Box::new(OpenCodeAdapter::default()),
                Box::new(GeminiCliAdapter::default()),
                Box::new(KiroAdapter::default()),
                Box::new(GenericAdapter::default()),
            ],
        }
    }
}

impl Default for BuiltinAgentRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentRegistry for BuiltinAgentRegistry {
    fn providers(&self) -> &[Box<dyn AgentProvider>] {
        &self.providers
    }
}
