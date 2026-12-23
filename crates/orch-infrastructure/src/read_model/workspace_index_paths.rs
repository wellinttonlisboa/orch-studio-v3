//! Global workspace index paths under `~/.orch-v3/`.

use std::path::PathBuf;

const ORCH_HOME_DIR: &str = ".orch-v3";
const INDEX_DB: &str = "index.db";

/// `~/.orch-v3/index.db`
#[must_use]
pub fn workspace_index_db_path() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(ORCH_HOME_DIR).join(INDEX_DB)
}
