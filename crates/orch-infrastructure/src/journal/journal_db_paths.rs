//! Journal SQLite paths under `~/.orch-v3/`.

use std::path::PathBuf;

const ORCH_HOME_DIR: &str = ".orch-v3";
const JOURNAL_DB: &str = "journal.db";

/// `~/.orch-v3/journal.db`
#[must_use]
pub fn journal_db_path() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(ORCH_HOME_DIR).join(JOURNAL_DB)
}
