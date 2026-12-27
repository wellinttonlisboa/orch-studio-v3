//! OpenCode: `opencode run --format json`.

use domain::{
    AgentItemKind, AgentItemState, AgentOutputChange, AgentUsage, FileChange, FileChangeKind,
};
use serde_json::Value;

use super::AgentOutputReader;
use super::diff::unified;
use super::json::{Numbering, content, number, object, text};
use super::tools::{ToolCall, ToolNames};
use super::usage_limit::usage_limit;

/// How the CLI words a refusal of its rules.
const REFUSALS: [&str; 2] = ["rejected permission", "prevents you from using"];

pub struct OpenCodeReader {
    tools: ToolNames,
    numbers: Numbering,
    usage: AgentUsage,
}

impl OpenCodeReader {
    pub fn new(tools: ToolNames) -> Self {
        Self { tools, numbers: Numbering::default(), usage: AgentUsage::default() }
    }

    /// Tools usually come once, when they end.
    fn tool(&self, part: &Value) -> AgentOutputChange {
        let (id, state) = (text(part, "/callID").to_owned(), &part["state"]);
        let kind = match self.tools.call(text(part, "/tool"), &state["input"]) {
            ToolCall::Plan(steps) => return AgentOutputChange::Plan(steps),
            ToolCall::Item(kind) => with_result(kind, &state["metadata"]),
        };
        let error = text(state, "/error");
        let ended = match text(state, "/status") {
            "completed" => ended_well(&kind),
            "error" if REFUSALS.iter().any(|words| error.contains(words)) => {
                AgentItemState::Declined
            }
            "error" => AgentItemState::Failed,
            _ => return AgentOutputChange::Started { id, parent_id: None, kind },
        };
        let output = if error.is_empty() { content(&state["output"]) } else { error.to_owned() };
        AgentOutputChange::Finished { id, state: ended, kind: Some(kind), output }
    }
}

impl AgentOutputReader for OpenCodeReader {
    fn read(&mut self, line: &str) -> Vec<AgentOutputChange> {
        let Some(event) = object(line) else { return self.numbers.unknown(line) };
        let part = &event["part"];
        match text(&event, "/type") {
            kind @ ("text" | "reasoning") => {
                let (id, text) = (text(part, "/id").to_owned(), text(part, "/text").to_owned());
                let kind = if kind == "text" {
                    AgentItemKind::Message { text }
                } else {
                    AgentItemKind::Reasoning { text }
                };
                vec![AgentOutputChange::Started { id, parent_id: None, kind }]
            }
            "tool_use" => vec![self.tool(part)],
            "step_start" => Vec::new(),
            "step_finish" => {
                let step = AgentUsage {
                    input_tokens: number(part, "/tokens/input"),
                    cached_input_tokens: number(part, "/tokens/cache/read"),
                    output_tokens: number(part, "/tokens/output"),
                    reasoning_tokens: number(part, "/tokens/reasoning"),
                    cost_usd: part["cost"].as_f64(),
                    is_final: text(part, "/reason") != "tool-calls",
                };
                self.usage = self.usage.plus(step);
                vec![AgentOutputChange::Usage(self.usage)]
            }
            "error" => {
                let message = [text(&event, "/error/data/message"), text(&event, "/error/name")];
                let message = message.into_iter().find(|own| !own.is_empty()).unwrap_or_default();
                let limit = usage_limit(message).map(AgentOutputChange::Limit);
                vec![limit.unwrap_or_else(|| self.numbers.error(message))]
            }
            _ => self.numbers.unknown(line),
        }
    }
}

/// The tool did its part even when its command went wrong.
pub(super) const fn ended_well(kind: &AgentItemKind) -> AgentItemState {
    match kind {
        AgentItemKind::Command { exit_code: Some(code), .. } if *code != 0 => {
            AgentItemState::Failed
        }
        _ => AgentItemState::Completed,
    }
}

/// The end of a call tells more than its arguments.
pub(super) fn with_result(kind: AgentItemKind, told: &Value) -> AgentItemKind {
    match kind {
        AgentItemKind::Command { command, .. } => AgentItemKind::Command {
            command,
            exit_code: told["exit"].as_i64().and_then(|code| code.try_into().ok()),
        },
        AgentItemKind::FileChange { files } => {
            let lines = unified(text(told, "/diff"));
            match files.first() {
                Some(file) if !lines.is_empty() => AgentItemKind::FileChange {
                    files: vec![FileChange::with_lines(
                        file.path.clone(),
                        FileChangeKind::Modified,
                        lines,
                    )],
                },
                _ => AgentItemKind::FileChange { files },
            }
        }
        other => other,
    }
}
