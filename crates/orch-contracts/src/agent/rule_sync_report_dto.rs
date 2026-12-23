//! Rule sync transport contract.

use orch_domain::RuleSyncReport;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::synced_rule_file_dto::SyncedRuleFileDto;

/// Provider-level sync row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentRuleSyncEntryDto {
    /// Agent kind slug.
    pub kind: String,
    /// Written files.
    pub written: Vec<SyncedRuleFileDto>,
    /// Unchanged files.
    pub unchanged: Vec<SyncedRuleFileDto>,
    /// Errors for this provider.
    pub errors: Vec<String>,
}

/// Full project sync report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RuleSyncReportDto {
    /// Project id.
    pub project_id: String,
    /// Per-provider outcomes.
    pub entries: Vec<AgentRuleSyncEntryDto>,
}

impl From<RuleSyncReport> for RuleSyncReportDto {
    fn from(value: RuleSyncReport) -> Self {
        Self {
            project_id: value.project_id().as_str().to_owned(),
            entries: value
                .entries()
                .iter()
                .map(|entry| AgentRuleSyncEntryDto {
                    kind: entry.kind().as_str().to_owned(),
                    written: entry.written().iter().cloned().map(Into::into).collect(),
                    unchanged: entry.unchanged().iter().cloned().map(Into::into).collect(),
                    errors: entry.errors().to_vec(),
                })
                .collect(),
        }
    }
}
