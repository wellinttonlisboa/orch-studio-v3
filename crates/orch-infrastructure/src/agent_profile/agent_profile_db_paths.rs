//! Global agent profile SQLite paths.

use std::path::PathBuf;

const ORCH_HOME_DIR: &str = ".orch-v3";
const DB_FILE: &str = "agent_profiles.db";

/// `~/.orch-v3/agent_profiles.db`
#[must_use]
pub fn agent_profile_db_path() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(ORCH_HOME_DIR).join(DB_FILE)
}
