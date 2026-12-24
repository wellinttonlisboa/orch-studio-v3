//! Global skills paths under `~/.orch-v3/skills`.

use std::path::PathBuf;

const ORCH_HOME_DIR: &str = ".orch-v3";
const SKILLS_DIR: &str = "skills";

/// `~/.orch-v3/skills`
#[must_use]
pub fn global_skills_root() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(ORCH_HOME_DIR).join(SKILLS_DIR)
}
