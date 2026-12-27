//! DTOs for Tier 3 managed agent hook install / inspect reports.

use domain::HookInstallReport;
use serde::{Deserialize, Serialize};
use specta::Type;

/// One managed file touched while syncing hooks for an agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct InstalledHookFileDto {
    /// Path relative to the project root.
    pub relative_path: String,
    /// Install lifecycle action (`add`, `update`, `remove`, …).
    pub action: String,
}

/// Per-agent hook slice in an install or status report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentHookEntryDto {
    /// Agent discriminator (for example `claude`, `gemini`).
    pub kind: String,
    /// Files changed for this agent during the operation.
    pub files: Vec<InstalledHookFileDto>,
    /// Whether Code Studio considers hooks installed for this agent.
    pub installed: bool,
    /// Non-fatal errors collected while applying hooks.
    pub errors: Vec<String>,
}

/// Full hook install or inspect payload returned to clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct HookInstallReportDto {
    /// Project the operation targeted.
    pub project_id: String,
    /// One entry per supported agent kind.
    pub entries: Vec<AgentHookEntryDto>,
}

impl From<HookInstallReport> for HookInstallReportDto {
    fn from(value: HookInstallReport) -> Self {
        Self {
            project_id: value.project_id().as_str().to_owned(),
            entries: value
                .entries()
                .iter()
                .map(|entry| AgentHookEntryDto {
                    kind: entry.kind().as_str().to_owned(),
                    files: entry
                        .files()
                        .iter()
                        .map(|f| InstalledHookFileDto {
                            relative_path: f.relative_path().to_owned(),
                            action: f.action().as_str().to_owned(),
                        })
                        .collect(),
                    installed: entry.installed(),
                    errors: entry.errors().to_vec(),
                })
                .collect(),
        }
    }
}
