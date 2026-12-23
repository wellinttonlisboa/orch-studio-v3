//! Global notification persistence paths.

use std::path::PathBuf;

const ORCH_HOME_DIR: &str = ".orch-v3";
const SUBSCRIPTIONS_FILE: &str = "push_subscriptions.json";
const ATTENTION_ACKS_FILE: &str = "attention_acks.json";

/// `~/.orch-v3/push_subscriptions.json`
#[must_use]
pub fn push_subscriptions_path() -> PathBuf {
    orch_home().join(SUBSCRIPTIONS_FILE)
}

/// `~/.orch-v3/attention_acks.json`
#[must_use]
pub fn attention_acks_path() -> PathBuf {
    orch_home().join(ATTENTION_ACKS_FILE)
}

fn orch_home() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(ORCH_HOME_DIR)
}
