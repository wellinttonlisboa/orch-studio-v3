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
}
