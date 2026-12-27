//! Claude Code: `--output-format stream-json --verbose`.

use std::collections::HashMap;

use domain::{
    AgentItemKind, AgentItemState, AgentOutputChange, AgentUsage, DiffLine, FileChange,
    FileChangeKind, PlanStep, PlanStepState, UsageLimit,
};
use serde_json::Value;

use super::json::{Numbering, content, number, object, text};
use super::tools::{ToolCall, ToolNames, step_state};
use super::usage_limit::usage_limit;
use super::{AgentOutputReader, diff};

/// Events that say nothing to a person.
const SILENT: [&str; 4] = ["stream_event", "control_request", "control_response", "keep_alive"];
/// How the CLI words a refusal inside the answer of a tool.
const REFUSALS: [&str; 2] = ["requested permissions to", "has been denied"];

pub struct ClaudeCodeReader {
    tools: ToolNames,
    numbers: Numbering,
    calls: HashMap<String, AgentItemKind>,
    tasks: Vec<PlanStep>,
    /// Usage of the messages that ended, and of the one that is coming, with its id.
    usage: (AgentUsage, String, AgentUsage),
}

impl ClaudeCodeReader {
    pub fn new(tools: ToolNames) -> Self {
        Self {
            tools,
            numbers: Numbering::default(),
            calls: HashMap::new(),
            tasks: Vec::new(),
            usage: (AgentUsage::default(), String::new(), AgentUsage::default()),
        }
    }

    fn assistant(&mut self, event: &Value) -> Vec<AgentOutputChange> {
        let parent = event["parent_tool_use_id"].as_str().map(str::to_owned);
        let mut changes = Vec::new();
        if parent.is_none() {
            let model = text(event, "/message/model");
            // The CLI answers by itself, for a limit for example, under the name `<synthetic>`.
            if !model.is_empty() && !model.starts_with('<') {
                changes.push(AgentOutputChange::Model(model.to_owned()));
            }
            changes.extend(self.count(text(event, "/message/id"), &event["message"]["usage"]));
        }
        for block in event["message"]["content"].as_array().into_iter().flatten() {
            let kind = match text(block, "/type") {
                "text" => {
                    let text = text(block, "/text");
                    if let Some(limit) = usage_limit(text) {
                        changes.push(AgentOutputChange::Limit(limit));
                        continue;
                    }
                    AgentItemKind::Message { text: text.to_owned() }
                }
                "thinking" | "redacted_thinking" => {
                    AgentItemKind::Reasoning { text: text(block, "/thinking").to_owned() }
                }
                "tool_use" => {
                    changes.extend(self.tool_use(block, parent.clone()));
                    continue;
                }
                _ => continue,
            };
            let id = self.numbers.next("text");
            changes.push(AgentOutputChange::Started { id, parent_id: parent.clone(), kind });
        }
        changes
    }

    fn tool_use(&mut self, block: &Value, parent_id: Option<String>) -> Option<AgentOutputChange> {
        let (id, name, input) = (text(block, "/id"), text(block, "/name"), &block["input"]);
        match name {
            "TaskCreate" => {
                let text = text(input, "/subject").to_owned();
                self.tasks.push(PlanStep { text, state: PlanStepState::Pending });
                return Some(AgentOutputChange::Plan(self.tasks.clone()));
            }
            "TaskUpdate" => {
                let number = text(input, "/taskId").parse::<usize>().ok()?;
                let step = self.tasks.get_mut(number.checked_sub(1)?)?;
                step.state = step_state(input["status"].as_str()?);
                return Some(AgentOutputChange::Plan(self.tasks.clone()));
            }
            _ => {}
        }
        match self.tools.call(name, input) {
            ToolCall::Plan(steps) => {
                (parent_id.is_none()).then_some(AgentOutputChange::Plan(steps))
            }
            ToolCall::Item(kind) => {
                self.calls.insert(id.to_owned(), kind.clone());
                Some(AgentOutputChange::Started { id: id.to_owned(), parent_id, kind })
            }
        }
    }

    fn tool_results(&mut self, event: &Value) -> Vec<AgentOutputChange> {
        let blocks = event["message"]["content"].as_array().into_iter().flatten();
        blocks
            .filter(|block| text(block, "/type") == "tool_result")
            .filter_map(|block| {
                let id = text(block, "/tool_use_id");
                let kind = self.calls.remove(id)?;
                let output = content(&block["content"]);
                let failed = block["is_error"].as_bool().unwrap_or(false);
                let state = if failed && REFUSALS.iter().any(|words| output.contains(words)) {
                    AgentItemState::Declined
                } else if failed {
                    AgentItemState::Failed
                } else {
                    AgentItemState::Completed
                };
                let kind = self.with_result(kind, &event["tool_use_result"], &output, failed);
                Some(AgentOutputChange::Finished {
                    id: id.to_owned(),
                    state,
                    kind: Some(kind),
                    output,
                })
            })
            .collect()
    }

    /// The end of a call tells more than its beginning: where the lines are, and the exit code.
    fn with_result(
        &self,
        kind: AgentItemKind,
        result: &Value,
        output: &str,
        failed: bool,
    ) -> AgentItemKind {
        match kind {
            AgentItemKind::Command { command, .. } => {
                let code = output.strip_prefix("Exit code ").and_then(|own| own.lines().next());
                let told = code.and_then(|code| code.trim().parse().ok());
                AgentItemKind::Command { command, exit_code: told.or((!failed).then_some(0)) }
            }
            AgentItemKind::FileChange { files } => {
                let lines = patch_lines(&result["structuredPatch"]);
                let path = text(result, "/filePath");
                if lines.is_empty() || path.is_empty() {
                    return AgentItemKind::FileChange { files };
                }
                let path = self.tools.path(path);
                let change = FileChange::with_lines(path, FileChangeKind::Modified, lines);
                AgentItemKind::FileChange { files: vec![change] }
            }
            other => other,
        }
    }

    /// The same message comes in many events, one for each block, with its usage so far.
    fn count(&mut self, id: &str, usage: &Value) -> Option<AgentOutputChange> {
        let now = tokens(usage)?;
        let (done, last, current) = &mut self.usage;
        if last != id {
            *done = done.plus(*current);
            id.clone_into(last);
        }
        *current = now;
        Some(AgentOutputChange::Usage(done.plus(now)))
    }

    fn result(&mut self, event: &Value) -> Vec<AgentOutputChange> {
        let mut changes = Vec::new();
        let usage = AgentUsage {
            cost_usd: event["total_cost_usd"].as_f64(),
            is_final: true,
            ..tokens(&event["usage"]).unwrap_or_default()
        };
        changes.push(AgentOutputChange::Usage(usage));
        for denial in event["permission_denials"].as_array().into_iter().flatten() {
            changes.push(AgentOutputChange::Finished {
                id: text(denial, "/tool_use_id").to_owned(),
                state: AgentItemState::Declined,
                kind: None,
                output: String::new(),
            });
        }
        let answer = text(event, "/result");
        if event["is_error"].as_bool().unwrap_or(false) {
            changes.push(usage_limit(answer).map_or_else(
                || {
                    let words = if answer.is_empty() { text(event, "/subtype") } else { answer };
                    self.numbers.error(words)
                },
                AgentOutputChange::Limit,
            ));
        } else {
            changes.push(AgentOutputChange::Answer(answer.to_owned()));
        }
        changes
    }
}

impl AgentOutputReader for ClaudeCodeReader {
    fn read(&mut self, line: &str) -> Vec<AgentOutputChange> {
        let Some(event) = object(line) else { return self.numbers.unknown(line) };
        match text(&event, "/type") {
            "assistant" => self.assistant(&event),
            "user" => self.tool_results(&event),
            "result" => self.result(&event),
            "system" if text(&event, "/subtype") == "compact_boundary" => {
                vec![AgentOutputChange::Started {
                    id: self.numbers.next("compaction"),
                    parent_id: None,
                    kind: AgentItemKind::ContextCompaction,
                }]
            }
            "system" => match text(&event, "/model") {
                "" => Vec::new(),
                model => vec![AgentOutputChange::Model(model.to_owned())],
            },
            "rate_limit_event" => {
                let info = &event["rate_limit_info"];
                if text(info, "/status") != "rejected" {
                    return Vec::new();
                }
                let resets_at_unix_ms =
                    number(info, "/resetsAt").map(|seconds| seconds.saturating_mul(1_000));
                vec![AgentOutputChange::Limit(UsageLimit { resets_at_unix_ms })]
            }
            silent if SILENT.contains(&silent) => Vec::new(),
            _ => self.numbers.unknown(line),
        }
    }
}

fn tokens(usage: &Value) -> Option<AgentUsage> {
    let input = number(usage, "/input_tokens")?;
    Some(AgentUsage {
        input_tokens: Some(
            input + number(usage, "/cache_creation_input_tokens").unwrap_or_default(),
        ),
        cached_input_tokens: number(usage, "/cache_read_input_tokens"),
        output_tokens: number(usage, "/output_tokens"),
        ..AgentUsage::default()
    })
}

/// Hunks as the CLI gives them: `[{ oldStart, newStart, lines }]`.
fn patch_lines(hunks: &Value) -> Vec<DiffLine> {
    let hunks = hunks.as_array().into_iter().flatten();
    hunks
        .flat_map(|hunk| {
            let start = |name: &str| {
                hunk[name].as_u64().and_then(|own| u32::try_from(own).ok()).unwrap_or(1)
            };
            let mut place = (start("oldStart"), start("newStart"));
            let lines = hunk["lines"].as_array().into_iter().flatten().filter_map(Value::as_str);
            lines.filter_map(|own| diff::signed(own, &mut place)).collect::<Vec<_>>()
        })
        .collect()
}
