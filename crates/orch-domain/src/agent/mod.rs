//! Agent bounded context.

mod agent_capability_profile;
mod agent_kind;
mod agent_telemetry_event;
mod canonical_project_rules;
mod capabilities;
mod capability_source;
mod detected_agent;
mod error;
mod installed_agents_snapshot;
mod rule_sync_report;
mod synced_rule_file;
mod token_usage;

pub use agent_capability_profile::AgentCapabilityProfile;
pub use agent_kind::{AgentKind, AgentKindSlug};
pub use agent_telemetry_event::AgentTelemetryEvent;
pub use canonical_project_rules::CanonicalProjectRules;
pub use capabilities::AgentCapabilities;
pub use capability_source::CapabilitySource;
pub use detected_agent::DetectedAgent;
pub use error::AgentError;
pub use installed_agents_snapshot::InstalledAgentsSnapshot;
pub use rule_sync_report::{AgentRuleSyncEntry, RuleSyncReport};
pub use synced_rule_file::{SyncedRuleAction, SyncedRuleFile};
pub use token_usage::TokenUsage;
