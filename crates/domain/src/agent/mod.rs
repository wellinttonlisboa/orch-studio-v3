//! Agent bounded context.

mod agent_capability_profile;
mod agent_hook_entry;
mod agent_kind;
mod canonical_project_rules;
mod capabilities;
mod capability_source;
mod detected_agent;
mod error;
mod hook_install_report;
mod installed_agents_snapshot;
mod installed_hook_action;
mod installed_hook_file;
mod rule_sync_report;
mod synced_rule_file;

pub use agent_capability_profile::AgentCapabilityProfile;
pub use agent_hook_entry::AgentHookEntry;
pub use agent_kind::{AgentKind, AgentKindSlug};
pub use canonical_project_rules::CanonicalProjectRules;
pub use capabilities::AgentCapabilities;
pub use capability_source::CapabilitySource;
pub use detected_agent::DetectedAgent;
pub use error::AgentError;
pub use hook_install_report::HookInstallReport;
pub use installed_agents_snapshot::InstalledAgentsSnapshot;
pub use installed_hook_action::InstalledHookAction;
pub use installed_hook_file::InstalledHookFile;
pub use rule_sync_report::{AgentRuleSyncEntry, RuleSyncReport};
pub use synced_rule_file::{SyncedRuleAction, SyncedRuleFile};
