//! Built-in agent registry.

use std::sync::Arc;

use orch_application::agent::ports::{AgentProvider, AgentRegistry};

use super::adapters::{
    ClaudeCodeAdapter, CodexCliAdapter, CursorCliAdapter, GeminiCliAdapter, GenericAdapter,
    KiroAdapter, OpenCodeAdapter,
};
use super::detection_services::DetectionServices;

/// Registry wiring all first-party CLI adapters.
pub struct BuiltinAgentRegistry {
    providers: Vec<Box<dyn AgentProvider>>,
}

impl BuiltinAgentRegistry {
    /// Constructs the default adapter set.
    #[must_use]
    pub fn new(services: Arc<DetectionServices>) -> Self {
        Self {
            providers: vec![
                Box::new(ClaudeCodeAdapter::new(Arc::clone(&services))),
                Box::new(CodexCliAdapter::new(Arc::clone(&services))),
                Box::new(CursorCliAdapter::new(Arc::clone(&services))),
                Box::new(OpenCodeAdapter::new(Arc::clone(&services))),
                Box::new(GeminiCliAdapter::new(Arc::clone(&services))),
                Box::new(KiroAdapter::new(Arc::clone(&services))),
                Box::new(GenericAdapter::new(services)),
            ],
        }
    }
}

impl AgentRegistry for BuiltinAgentRegistry {
    fn providers(&self) -> &[Box<dyn AgentProvider>] {
        &self.providers
    }
}
