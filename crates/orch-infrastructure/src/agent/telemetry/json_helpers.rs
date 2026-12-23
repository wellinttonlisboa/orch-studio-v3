//! JSON helpers for telemetry parsers.

use orch_domain::{AgentTelemetryEvent, TokenUsage};
use serde_json::Value;

/// Parses a JSON line when valid; returns `None` for empty or non-JSON lines.
pub(super) fn parse_json_line(line: &str) -> Option<Value> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    serde_json::from_str(trimmed).ok()
}

pub(super) fn token_usage_from_object(obj: &Value) -> Option<TokenUsage> {
    let input = obj
        .get("input_tokens")
        .and_then(Value::as_u64)
        .or_else(|| obj.get("prompt_tokens").and_then(Value::as_u64))?;
    let output = obj
        .get("output_tokens")
        .and_then(Value::as_u64)
        .or_else(|| obj.get("completion_tokens").and_then(Value::as_u64))?;
    let cache_read = obj.get("cache_read_input_tokens").and_then(Value::as_u64);
    let cache_write = obj.get("cache_creation_input_tokens").and_then(Value::as_u64);
    let cost = obj
        .get("cost_usd")
        .and_then(Value::as_f64)
        .or_else(|| obj.get("total_cost_usd").and_then(Value::as_f64));
    Some(TokenUsage::new(input, output, cache_read, cache_write, cost))
}

pub(super) fn plain_line(line: &str) -> Vec<AgentTelemetryEvent> {
    let trimmed = line.trim_end_matches(['\r', '\n']);
    if trimmed.is_empty() {
        return Vec::new();
    }
    vec![AgentTelemetryEvent::PlainLine { line: trimmed.to_owned() }]
}

pub(super) fn str_field(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::parse_json_line;

    #[test]
    fn non_json_line_returns_none() {
        assert!(parse_json_line("Not JSON banner").is_none());
    }
}
