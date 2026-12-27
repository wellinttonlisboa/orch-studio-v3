//! [`AgentRegistry`] outbound port.

use super::agent_hook_installer::AgentHookInstaller;
use super::agent_provider::AgentProvider;
use super::agent_rule_synchronizer::AgentRuleSynchronizer;

/// Registry of all agent adapters.
pub trait AgentRegistry: Send + Sync {
    /// Every registered provider.
    fn providers(&self) -> &[Box<dyn AgentProvider>];

    /// Provider-specific rule synchronizers.
    fn rule_synchronizers(&self) -> &[Box<dyn AgentRuleSynchronizer>];

    /// Provider-specific native hook installers (Tier 3).
    fn hook_installers(&self) -> &[Box<dyn AgentHookInstaller>];
}
