#![allow(missing_docs)]

use orch_application::doctor::use_cases::export_support_bundle::SupportBundleSnapshot;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::doctor::DoctorReportDto;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SupportBundleDto {
    pub version: String,
    pub os: String,
    pub arch: String,
    #[specta(type = f64)]
    pub generated_at_unix_ms: i64,
    pub doctor: DoctorReportDto,
    #[specta(type = f64)]
    pub config_disk_usage_bytes: u64,
    #[specta(type = f64)]
    pub config_entries_scanned: u32,
    #[specta(type = f64)]
    pub worktree_count: u32,
    #[specta(type = f64)]
    pub agents_detected: u32,
    #[specta(type = f64)]
    pub agents_available: u32,
    #[specta(type = f64)]
    pub agent_profiles_count: u32,
    #[specta(type = f64)]
    pub journal_error_count_recent: u32,
}

impl From<SupportBundleSnapshot> for SupportBundleDto {
    fn from(value: SupportBundleSnapshot) -> Self {
        Self {
            version: value.version,
            os: value.os,
            arch: value.arch,
            generated_at_unix_ms: value.generated_at_unix_ms,
            doctor: value.doctor.into(),
            config_disk_usage_bytes: value.config_disk_usage_bytes,
            config_entries_scanned: value.config_entries_scanned,
            worktree_count: value.worktree_count,
            agents_detected: value.agents_detected,
            agents_available: value.agents_available,
            agent_profiles_count: value.agent_profiles_count,
            journal_error_count_recent: value.journal_error_count_recent,
        }
    }
}
