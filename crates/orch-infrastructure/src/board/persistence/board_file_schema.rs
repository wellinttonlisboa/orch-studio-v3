//! v3 board JSON schema (infrastructure only).

use serde::{Deserialize, Serialize};

/// Root board file under `.orch-v3/board.json`.
#[derive(Debug, Deserialize, Serialize)]
pub(super) struct BoardFile {
    pub(super) project_id: String,
    pub(super) cards: Vec<StoredCard>,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct StoredCard {
    pub(super) id: String,
    pub(super) title: String,
    #[serde(default)]
    pub(super) description: String,
    pub(super) status: String,
    #[serde(default = "default_card_type")]
    pub(super) card_type: String,
    #[serde(default = "default_card_size")]
    pub(super) card_size: String,
    #[serde(default = "default_card_phase")]
    pub(super) phase: String,
    #[serde(default)]
    pub(super) sprint_id: Option<String>,
    #[serde(default)]
    pub(super) spec_dir: Option<String>,
    #[serde(default)]
    pub(super) approved_gates: Vec<String>,
    #[serde(default)]
    pub(super) owner_handle: Option<String>,
    #[serde(default)]
    pub(super) label_ids: Vec<String>,
}

fn default_card_type() -> String {
    "feature".to_owned()
}

fn default_card_size() -> String {
    "medium".to_owned()
}

fn default_card_phase() -> String {
    "specify".to_owned()
}
