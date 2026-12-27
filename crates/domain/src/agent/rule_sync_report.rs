//! [`RuleSyncReport`] after syncing Code Studio rules to agent CLIs.

use super::agent_kind::AgentKindSlug;
use super::synced_rule_file::SyncedRuleFile;
use crate::project::ProjectId;

/// Per-provider sync outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRuleSyncEntry {
    kind: AgentKindSlug,
    written: Vec<SyncedRuleFile>,
    unchanged: Vec<SyncedRuleFile>,
    errors: Vec<String>,
}

impl AgentRuleSyncEntry {
    /// Aggregates one provider attempt.
    #[must_use]
    pub fn new(
        kind: AgentKindSlug,
        written: Vec<SyncedRuleFile>,
        unchanged: Vec<SyncedRuleFile>,
        errors: Vec<String>,
    ) -> Self {
        Self { kind, written, unchanged, errors }
    }

    /// Provider slug.
    #[must_use]
    pub fn kind(&self) -> &AgentKindSlug {
        &self.kind
    }

    /// Paths written this run.
    #[must_use]
    pub fn written(&self) -> &[SyncedRuleFile] {
        &self.written
    }

    /// Paths already up to date.
    #[must_use]
    pub fn unchanged(&self) -> &[SyncedRuleFile] {
        &self.unchanged
    }

    /// Non-fatal issues for this provider.
    #[must_use]
    pub fn errors(&self) -> &[String] {
        &self.errors
    }
}

/// Full project rule sync result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSyncReport {
    project_id: ProjectId,
    entries: Vec<AgentRuleSyncEntry>,
}

impl RuleSyncReport {
    /// Builds the report.
    #[must_use]
    pub fn new(project_id: ProjectId, entries: Vec<AgentRuleSyncEntry>) -> Self {
        Self { project_id, entries }
    }

    /// Project identifier.
    #[must_use]
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    /// Per-provider rows.
    #[must_use]
    pub fn entries(&self) -> &[AgentRuleSyncEntry] {
        &self.entries
    }
}
