//! Parses Claude Code `--output-format json` stdout.

/// Token usage and text extracted from a Claude JSON response.
#[derive(Debug, Clone, PartialEq)]
pub struct ClaudeJsonResponse {
    /// Primary result text.
    pub result_text: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub total_cost_usd: f64,
}

/// Parses Claude JSON output; returns `None` when the payload is not JSON.
pub fn parse_claude_json_response(stdout: &str) -> Option<ClaudeJsonResponse> {
    let trimmed = stdout.trim();
    let value: serde_json::Value = serde_json::from_str(trimmed).ok()?;
    let result_text = value
        .get("result")
        .and_then(|v| v.as_str())
        .or_else(|| value.get("content").and_then(|v| v.as_str()))
        .unwrap_or(trimmed)
        .to_owned();
    let usage = value.get("usage").unwrap_or(&serde_json::Value::Null);
    let input_tokens = usage.get("input_tokens").and_then(serde_json::Value::as_u64).unwrap_or(0);
    let output_tokens = usage.get("output_tokens").and_then(serde_json::Value::as_u64).unwrap_or(0);
    let total_cost_usd =
        value.get("total_cost_usd").and_then(serde_json::Value::as_f64).unwrap_or(0.0);
    Some(ClaudeJsonResponse { result_text, input_tokens, output_tokens, total_cost_usd })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_usage_fields() {
        let json = r#"{"result":"done","usage":{"input_tokens":12,"output_tokens":34},"total_cost_usd":0.05}"#;
        let parsed = parse_claude_json_response(json).expect("parse");
        assert_eq!(parsed.result_text, "done");
        assert_eq!(parsed.input_tokens, 12);
        assert_eq!(parsed.output_tokens, 34);
        assert!((parsed.total_cost_usd - 0.05).abs() < f64::EPSILON);
    }

    #[test]
    fn falls_back_to_plain_text() {
        assert!(parse_claude_json_response("plain prose").is_none());
    }
}
