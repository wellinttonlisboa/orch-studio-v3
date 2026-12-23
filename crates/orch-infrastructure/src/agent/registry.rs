//! Built-in agent registry.

use std::sync::Arc;

use orch_application::agent::ports::{
    AgentHookInstaller, AgentProvider, AgentRegistry, AgentRuleSynchronizer, AgentTelemetryParser,
};

use super::adapters::{
    ClaudeCodeAdapter, CodexCliAdapter, CursorCliAdapter, GeminiCliAdapter, GenericAdapter,
    KiroAdapter, OpenCodeAdapter,
};
use super::detection_services::DetectionServices;
use super::hook_install::{ClaudeCodeHookInstaller, GeminiCliHookInstaller, KiroHookInstaller};
use super::rule_sync::{
    ClaudeCodeRuleSynchronizer, CursorCliRuleSynchronizer, GeminiCliRuleSynchronizer,
    KiroRuleSynchronizer,
};
use super::telemetry::{
    ClaudeCodeTelemetryParser, CodexCliTelemetryParser, CursorCliTelemetryParser,
    GeminiCliTelemetryParser, GenericTelemetryParser, KiroTelemetryParser, OpenCodeTelemetryParser,
};

/// Registry wiring all first-party CLI adapters.
pub struct BuiltinAgentRegistry {
    providers: Vec<Box<dyn AgentProvider>>,
    telemetry_parsers: Vec<Box<dyn AgentTelemetryParser>>,
    rule_synchronizers: Vec<Box<dyn AgentRuleSynchronizer>>,
    hook_installers: Vec<Box<dyn AgentHookInstaller>>,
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
            telemetry_parsers: vec![
                Box::new(ClaudeCodeTelemetryParser::new()),
                Box::new(CodexCliTelemetryParser::new()),
                Box::new(CursorCliTelemetryParser::new()),
                Box::new(OpenCodeTelemetryParser::new()),
                Box::new(GeminiCliTelemetryParser::new()),
                Box::new(KiroTelemetryParser::new()),
                Box::new(GenericTelemetryParser::new()),
            ],
            rule_synchronizers: vec![
                Box::new(ClaudeCodeRuleSynchronizer::new()),
                Box::new(CursorCliRuleSynchronizer::new()),
                Box::new(GeminiCliRuleSynchronizer::new()),
                Box::new(KiroRuleSynchronizer::new()),
            ],
            hook_installers: vec![
                Box::new(ClaudeCodeHookInstaller::new()),
                Box::new(GeminiCliHookInstaller::new()),
                Box::new(KiroHookInstaller::new()),
            ],
        }
    }
}

impl AgentRegistry for BuiltinAgentRegistry {
    fn providers(&self) -> &[Box<dyn AgentProvider>] {
        &self.providers
    }

    fn telemetry_parsers(&self) -> &[Box<dyn AgentTelemetryParser>] {
        &self.telemetry_parsers
    }

    fn rule_synchronizers(&self) -> &[Box<dyn AgentRuleSynchronizer>] {
        &self.rule_synchronizers
    }

    fn hook_installers(&self) -> &[Box<dyn AgentHookInstaller>] {
        &self.hook_installers
    }
}
