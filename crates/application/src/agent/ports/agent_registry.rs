//! [`AgentRegistry`] outbound port.

use super::agent_hook_installer::AgentHookInstaller;
use super::agent_provider::AgentProvider;
use super::agent_rule_synchronizer::AgentRuleSynchronizer;
use super::agent_telemetry_parser::AgentTelemetryParser;

/// Registry of all agent adapters.
pub trait AgentRegistry: Send + Sync {
    /// Every registered provider.
    fn providers(&self) -> &[Box<dyn AgentProvider>];

    /// Structured telemetry parsers (Tier 2).
    fn telemetry_parsers(&self) -> &[Box<dyn AgentTelemetryParser>];

    /// Provider-specific rule synchronizers.
    fn rule_synchronizers(&self) -> &[Box<dyn AgentRuleSynchronizer>];

    /// Provider-specific native hook installers (Tier 3).
    fn hook_installers(&self) -> &[Box<dyn AgentHookInstaller>];
}
