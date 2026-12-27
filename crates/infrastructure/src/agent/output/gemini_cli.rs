//! Gemini CLI: `--output-format stream-json`.

use std::collections::HashMap;

use domain::{AgentItemKind, AgentItemState, AgentOutputChange, AgentUsage};
use serde_json::Value;

use super::AgentOutputReader;
use super::json::{Numbering, content, number, object, text};
use super::tools::{ToolCall, ToolNames};
use super::usage_limit::usage_limit;

/// How the CLI words a refusal of its policies.
const REFUSALS: [&str; 2] = ["denied by policy", "not allowed"];

pub struct GeminiCliReader {
    tools: ToolNames,
    numbers: Numbering,
    /// The text that is coming, in pieces.
    text: Option<String>,
    calls: HashMap<String, AgentItemKind>,
}

impl GeminiCliReader {
    pub fn new(tools: ToolNames) -> Self {
        Self { tools, numbers: Numbering::default(), text: None, calls: HashMap::new() }
    }

    fn failure(&mut self, message: &str) -> AgentOutputChange {
        usage_limit(message).map_or_else(|| self.numbers.error(message), AgentOutputChange::Limit)
    }

    fn tool_result(&mut self, event: &Value) -> Option<AgentOutputChange> {
        let id = text(event, "/tool_id");
        let kind = self.calls.remove(id)?;
        let failed = text(event, "/status") == "error";
        let reason = text(event, "/error/message");
        // What the permissions do not grant is not even offered to the agent.
        let missing = text(event, "/error/type") == "tool_not_registered";
        let known = !matches!(kind, AgentItemKind::Tool { .. });
        let refused = REFUSALS.iter().any(|words| reason.contains(words)) || (missing && known);
        let state = if failed && refused {
            AgentItemState::Declined
        } else if failed {
            AgentItemState::Failed
        } else {
            AgentItemState::Completed
        };
        let output = if reason.is_empty() { content(&event["output"]) } else { reason.to_owned() };
        Some(AgentOutputChange::Finished { id: id.to_owned(), state, kind: Some(kind), output })
    }
}

impl AgentOutputReader for GeminiCliReader {
    fn read(&mut self, line: &str) -> Vec<AgentOutputChange> {
        let Some(event) = object(line) else { return self.numbers.unknown(line) };
        let kind = text(&event, "/type");
        if kind == "message" {
            if text(&event, "/role") == "user" {
                return Vec::new();
            }
            let id = self.text.get_or_insert_with(|| self.numbers.next("text")).clone();
            let text = text(&event, "/content").to_owned();
            return vec![AgentOutputChange::Appended { id, reasoning: false, text }];
        }
        self.text = None;
        match kind {
            "init" => vec![AgentOutputChange::Model(text(&event, "/model").to_owned())],
            "tool_use" => {
                let id = text(&event, "/tool_id").to_owned();
                match self.tools.call(text(&event, "/tool_name"), &event["parameters"]) {
                    ToolCall::Plan(steps) => vec![AgentOutputChange::Plan(steps)],
                    ToolCall::Item(kind) => {
                        self.calls.insert(id.clone(), kind.clone());
                        vec![AgentOutputChange::Started { id, parent_id: None, kind }]
                    }
                }
            }
            "tool_result" => self.tool_result(&event).into_iter().collect(),
            "error" => vec![self.failure(text(&event, "/message"))],
            "result" => {
                let mut changes: Vec<_> = usage(&event["stats"]).into_iter().collect();
                if text(&event, "/status") == "error" {
                    changes.push(self.failure(text(&event, "/error/message")));
                }
                changes
            }
            _ => self.numbers.unknown(line),
        }
    }
}

/// The CLI counts the cache inside the input, and does not tell a cost.
fn usage(stats: &Value) -> Option<AgentOutputChange> {
    let cached = number(stats, "/cached");
    Some(AgentOutputChange::Usage(AgentUsage {
        input_tokens: Some(
            number(stats, "/input_tokens")?.saturating_sub(cached.unwrap_or_default()),
        ),
        cached_input_tokens: cached,
        output_tokens: number(stats, "/output_tokens"),
        is_final: true,
        ..AgentUsage::default()
    }))
}
