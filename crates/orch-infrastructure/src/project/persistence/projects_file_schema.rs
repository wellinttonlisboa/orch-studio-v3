//! On-disk JSON schema (v3).

use serde::{Deserialize, Serialize};

/// Root projects file.
#[derive(Debug, Deserialize, Serialize)]
pub(super) struct ProjectsFile {
    pub(super) projects: Vec<StoredProject>,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct StoredProject {
    pub(super) id: String,
    pub(super) display_name: String,
    pub(super) path: String,
    #[serde(default)]
    pub(super) favorite: bool,
    #[serde(default)]
    pub(super) last_opened_at: Option<String>,
    #[serde(default)]
    pub(super) stack_tags: Vec<String>,
    #[serde(default = "default_kind")]
    pub(super) kind: String,
    #[serde(default = "default_health")]
    pub(super) health_status: String,
}

fn default_kind() -> String {
    orch_domain::ProjectKind::default().as_str().to_owned()
}

fn default_health() -> String {
    orch_domain::ProjectHealthStatus::default().as_str().to_owned()
}
