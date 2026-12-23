#![allow(missing_docs)]

use orch_domain::HookInstallReport;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct InstalledHookFileDto {
    pub relative_path: String,
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentHookEntryDto {
    pub kind: String,
    pub files: Vec<InstalledHookFileDto>,
    pub installed: bool,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct HookInstallReportDto {
    pub project_id: String,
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
