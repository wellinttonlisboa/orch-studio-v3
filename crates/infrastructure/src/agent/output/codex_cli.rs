//! Codex: `codex exec --json`.

use domain::{
    AgentItemKind, AgentItemState, AgentOutputChange, AgentUsage, FileChange, FileChangeKind,
    PlanStep, PlanStepState,
};
use serde_json::Value;

use super::json::{Numbering, content, number, object, text};
use super::tools::ToolNames;
use super::usage_limit::usage_limit;
use super::{AgentOutputReader, diff};

pub struct CodexCliReader {
    tools: ToolNames,
    numbers: Numbering,
}

impl CodexCliReader {
    pub fn new(tools: ToolNames) -> Self {
        Self { tools, numbers: Numbering::default() }
    }

    pub(super) fn item(&mut self, item: &Value, ended: bool, line: &str) -> Vec<AgentOutputChange> {
        let id = text(item, "/id").to_owned();
        let mut output = String::new();
        let kind = match text(item, "/type") {
            "agent_message" | "assistant_message" => {
                let text = text(item, "/text").to_owned();
                // Each message replaces the one before: the last one is the answer.
                return vec![
                    AgentOutputChange::Started {
                        id,
                        parent_id: None,
                        kind: AgentItemKind::Message { text: text.clone() },
                    },
                    AgentOutputChange::Answer(text),
                ];
            }
            "reasoning" => AgentItemKind::Reasoning { text: text(item, "/text").to_owned() },
            "todo_list" => return vec![AgentOutputChange::Plan(steps(&item["items"]))],
            // A warning is about the CLI, not about the work.
            "error" if text(item, "/severity") == "warning" => return Vec::new(),
            "error" => return vec![self.failure(text(item, "/message"))],
            "command_execution" => {
                text(item, "/aggregated_output").clone_into(&mut output);
                AgentItemKind::Command {
                    command: without_shell(text(item, "/command")),
                    exit_code: item["exit_code"].as_i64().and_then(|code| code.try_into().ok()),
                }
            }
            "file_change" => AgentItemKind::FileChange {
                files: item["changes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|change| self.file_change(change))
                    .collect(),
            },
            "mcp_tool_call" => {
                let error = text(item, "/error/message");
                output = if error.is_empty() {
                    content(&item["result"]["content"])
                } else {
                    error.to_owned()
                };
                AgentItemKind::McpTool {
                    server: text(item, "/server").to_owned(),
                    tool: text(item, "/tool").to_owned(),
                }
            }
            "collab_tool_call" => {
                AgentItemKind::Subagent { task: text(item, "/prompt").to_owned() }
            }
            "web_search" => AgentItemKind::Web { query: text(item, "/query").to_owned() },
            "tool_call" => {
                AgentItemKind::Tool { name: text(item, "/tool").to_owned(), subject: String::new() }
            }
            "context_compaction" => AgentItemKind::ContextCompaction,
            _ => return self.numbers.unknown(line),
        };
        if !ended {
            return vec![AgentOutputChange::Started { id, parent_id: None, kind }];
        }
        let state = match text(item, "/status") {
            "failed" => AgentItemState::Failed,
            "declined" => AgentItemState::Declined,
            _ => AgentItemState::Completed,
        };
        vec![AgentOutputChange::Finished { id, state, kind: Some(kind), output }]
    }

    /// `codex exec` names the files; `codex app-server` also gives a diff, or the whole text of a
    /// file that begins or ends.
    fn file_change(&self, change: &Value) -> FileChange {
        let path = self.tools.path(text(change, "/path"));
        let own = change["kind"].as_str().unwrap_or_else(|| text(change, "/kind/type"));
        let diff = change["diff"].as_str();
        let (kind, lines) = match own {
            "add" => (FileChangeKind::Created, diff.map(diff::created)),
            "delete" => (FileChangeKind::Deleted, diff.map(diff::deleted)),
            _ => (FileChangeKind::Modified, diff.map(diff::unified)),
        };
        match lines {
            Some(lines) => FileChange::with_lines(path, kind, lines),
            None => FileChange::named(path, kind),
        }
    }

    pub(super) fn failure(&mut self, message: &str) -> AgentOutputChange {
        usage_limit(message).map_or_else(|| self.numbers.error(message), AgentOutputChange::Limit)
    }
}

impl AgentOutputReader for CodexCliReader {
    fn read(&mut self, line: &str) -> Vec<AgentOutputChange> {
        let Some(event) = object(line) else { return self.numbers.unknown(line) };
        match text(&event, "/type") {
            "item.started" | "item.updated" => self.item(&event["item"], false, line),
            "item.completed" => self.item(&event["item"], true, line),
            "turn.completed" => usage(&event["usage"]).into_iter().collect(),
            "turn.failed" => vec![self.failure(text(&event, "/error/message"))],
            "error" => vec![self.failure(text(&event, "/message"))],
            "thread.started" | "turn.started" => Vec::new(),
            _ => self.numbers.unknown(line),
        }
    }
}

/// The CLI counts the cache inside the input, and does not tell a cost.
fn usage(usage: &Value) -> Option<AgentOutputChange> {
    let cached = number(usage, "/cached_input_tokens");
    Some(AgentOutputChange::Usage(AgentUsage {
        input_tokens: Some(
            number(usage, "/input_tokens")?.saturating_sub(cached.unwrap_or_default()),
        ),
        cached_input_tokens: cached,
        output_tokens: number(usage, "/output_tokens"),
        reasoning_tokens: number(usage, "/reasoning_output_tokens"),
        cost_usd: None,
        is_final: true,
    }))
}

/// The list only tells what is done.
fn steps(items: &Value) -> Vec<PlanStep> {
    let items = items.as_array().into_iter().flatten();
    items
        .map(|item| PlanStep {
            text: text(item, "/text").to_owned(),
            state: if item["completed"].as_bool().unwrap_or(false) {
                PlanStepState::Completed
            } else {
                PlanStepState::Pending
            },
        })
        .collect()
}

/// `/bin/zsh -lc 'npm test'` is `npm test` for a person.
pub fn without_shell(command: &str) -> String {
    let Some((shell, own)) = command.split_once(" -lc ") else { return command.to_owned() };
    if shell.contains(' ') {
        return command.to_owned();
    }
    let quoted = |quote: char| own.strip_prefix(quote).and_then(|own| own.strip_suffix(quote));
    quoted('\'').or_else(|| quoted('"')).unwrap_or(own).to_owned()
}
