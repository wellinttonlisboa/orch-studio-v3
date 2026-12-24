//! Global skills directory under the runtime config dir.

use std::path::{Path, PathBuf};

const SKILLS_DIR: &str = "skills";

/// `<config_dir>/skills`
#[must_use]
pub fn global_skills_root(config_dir: &Path) -> PathBuf {
    config_dir.join(SKILLS_DIR)
}
