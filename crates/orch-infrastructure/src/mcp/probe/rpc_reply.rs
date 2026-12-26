//! Recognizes JSON-RPC replies.

use orch_domain::McpProbeFailure;
use serde_json::Value;

use super::probe_error::ProbeError;

/// `Some` when `message` answers the request `id`: its result, or the error the server gave.
pub fn reply_to(id: i64, message: &Value) -> Option<Result<Value, ProbeError>> {
    if message.get("id").and_then(Value::as_i64) != Some(id) {
        return None;
    }
    if let Some(error) = message.get("error") {
        let text = error.get("message").and_then(Value::as_str).unwrap_or_default();
        return Some(Err(ProbeError::new(McpProbeFailure::Rejected, text)));
    }
    message.get("result").cloned().map(Ok)
}
