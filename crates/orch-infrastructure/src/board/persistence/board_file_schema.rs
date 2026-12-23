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
}
