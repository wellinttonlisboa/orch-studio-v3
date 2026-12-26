//! Parses ```orch-questions fenced JSON blocks.

use orch_application::shared::ports::PortError;
use orch_domain::AgentQuestionChoice;

const FENCE_START: &str = "```orch-questions";

/// One clarifying question parsed from agent output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedOrchQuestion {
    pub prompt: String,
    pub choices: Vec<AgentQuestionChoice>,
    pub allow_custom: bool,
}

/// Extracts and parses all orch-questions blocks from agent text.
pub fn parse_orch_questions_blocks(text: &str) -> Result<Vec<ParsedOrchQuestion>, PortError> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(FENCE_START) {
        let after_label = &rest[start + FENCE_START.len()..];
        let content_start = after_label.strip_prefix('\n').unwrap_or(after_label);
        let Some(end) = content_start.find("```") else {
            break;
        };
        let json_body = content_start[..end].trim();
        out.extend(parse_questions_json(json_body)?);
        rest = &content_start[end + 3..];
    }
    Ok(out)
}

fn parse_questions_json(json_body: &str) -> Result<Vec<ParsedOrchQuestion>, PortError> {
    let value: serde_json::Value = serde_json::from_str(json_body)
        .map_err(|e| PortError::Validation(format!("invalid orch-questions json: {e}")))?;
    let items = value
        .as_array()
        .ok_or_else(|| PortError::Validation("orch-questions must be a json array".to_owned()))?;
    let mut parsed = Vec::new();
    for item in items {
        let prompt = item
            .get("question")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                PortError::Validation("orch-questions item missing question".to_owned())
            })?
            .to_owned();
        let allow_custom =
            item.get("allow_custom").and_then(serde_json::Value::as_bool).unwrap_or(true);
        let mut choices = Vec::new();
        if let Some(options) = item.get("options").and_then(|v| v.as_array()) {
            for (index, option) in options.iter().enumerate() {
                if let Some(label) = option.as_str() {
                    let id = format!("opt-{index}");
                    let choice = AgentQuestionChoice::new(id, label)
                        .map_err(|e| PortError::Validation(e.to_string()))?;
                    choices.push(choice);
                }
            }
        }
        parsed.push(ParsedOrchQuestion { prompt, choices, allow_custom });
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fenced_array() {
        let text = "intro\n```orch-questions\n[{\"question\":\"Pick env\",\"options\":[\"dev\",\"prod\"],\"allow_custom\":false}]\n```\n";
        let items = parse_orch_questions_blocks(text).expect("parse");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].prompt, "Pick env");
        assert_eq!(items[0].choices.len(), 2);
    }
}
