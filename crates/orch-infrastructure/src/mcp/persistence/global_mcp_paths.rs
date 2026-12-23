//! Global MCP config paths.

use std::path::PathBuf;

const ORCH_HOME_DIR: &str = ".orch-v3";
const MCP_FILE: &str = "mcp.json";

/// `~/.orch-v3/mcp.json`
#[must_use]
pub fn global_mcp_file() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(ORCH_HOME_DIR)
        .join(MCP_FILE)
}