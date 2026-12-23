//! Monotonic unique suffixes for flow entity ids.

use std::sync::atomic::{AtomicU64, Ordering};

static FLOW_ID_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Returns `prefix-{unix_ms}-{counter}` suitable for approval/question ids.
pub fn flow_entity_id(prefix: &str, unix_ms: i64) -> String {
    let seq = FLOW_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{unix_ms}-{seq}")
}
