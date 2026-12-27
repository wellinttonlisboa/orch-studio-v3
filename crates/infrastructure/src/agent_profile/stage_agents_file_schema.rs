//! JSON of `stage-agents.json`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Agents picked by stage.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct StageAgentsFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) default_provider: Option<String>,
    #[serde(default)]
    pub(super) stages: BTreeMap<String, StoredStageAgent>,
}

/// Pick of one stage.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct StoredStageAgent {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) profile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) provider: Option<String>,
}
