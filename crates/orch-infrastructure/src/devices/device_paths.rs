//! Global device registry paths.

use std::path::PathBuf;

const ORCH_HOME_DIR: &str = ".orch-v3";
const DEVICES_FILE: &str = "devices.json";

/// `~/.orch-v3/devices.json`
#[must_use]
pub fn devices_file_path() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(ORCH_HOME_DIR).join(DEVICES_FILE)
}
