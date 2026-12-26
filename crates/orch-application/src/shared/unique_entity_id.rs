//! Ids that never repeat, also when several processes create records in the same millisecond.

use std::sync::atomic::{AtomicU64, Ordering};

static CREATED: AtomicU64 = AtomicU64::new(0);

/// Returns `prefix-{unix_ms}-{process}-{counter}`: the app, the command line, and an agent's MCP
/// server write to the same storage.
pub fn unique_entity_id(prefix: &str, unix_ms: i64) -> String {
    let created = CREATED.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{unix_ms}-{}-{created}", std::process::id())
}
