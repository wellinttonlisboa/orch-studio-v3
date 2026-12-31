//! v3 board JSON schema (infrastructure only).

use serde::{Deserialize, Serialize};

/// Root board file under `.code/board.json`.
#[derive(Debug, Deserialize, Serialize)]
pub(super) struct BoardFile {
    pub(super) project_id: String,
    pub(super) cards: Vec<StoredCard>,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct StoredCard {
    pub(super) id: String,
    #[serde(default)]
    pub(super) human_id: Option<String>,
    pub(super) title: String,
    #[serde(default)]
    pub(super) description: String,
    /// Written when cards had types. It becomes a label.
    #[serde(default, skip_serializing)]
    pub(super) card_type: Option<String>,
    #[serde(default = "default_card_size")]
    pub(super) card_size: String,
    /// Missing in a card this version cannot read.
    #[serde(default)]
    pub(super) stage: String,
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

fn default_card_size() -> String {
    "medium".to_owned()
}
