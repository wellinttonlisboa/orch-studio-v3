//! Codex: `codex app-server`.

use domain::{
    AgentItemKind, AgentItemState, AgentOutputChange, AgentUsage, FileChange, FileChangeKind,
    PlanStep, UsageLimit,
};
use serde_json::{Value, json};

use super::json::{Numbering, content, number, object, text};
use super::tools::{ToolNames, step_state};
use super::usage_limit::usage_limit;
use super::{AgentOutputReader, diff};

/// Things of the protocol that are not work of the agent.
const SILENT: [&str; 5] =
    ["userMessage", "hookPrompt", "functionCallOutput", "sleep", "subAgentActivity"];

pub struct CodexReader {
    tools: ToolNames,
    numbers: Numbering,
    usage: AgentUsage,
    /// The turn of this run, and what the thread used before it: the CLI tells the sum of all.
    turn: Option<String>,
    before: Option<Value>,
    /// Tokens in the memory of the model, and when it began to sum itself up.
    in_context: Option<u64>,
    summed_from: Option<u64>,
    /// When the plan is available again, once it runs out.
    resets_at_unix_ms: Option<u64>,
}

impl CodexReader {
    pub fn new(tools: ToolNames) -> Self {
        Self {
            tools,
            numbers: Numbering::default(),
            usage: AgentUsage::default(),
            turn: None,
            before: None,
            in_context: None,
            summed_from: None,
            resets_at_unix_ms: None,
        }
    }

    /// Why a turn failed.
    pub fn failure(&mut self, error: &Value) -> AgentOutputChange {
        if error["codexErrorInfo"] == json!("usageLimitExceeded") {
            let resets_at_unix_ms = self.resets_at_unix_ms;
            return AgentOutputChange::Limit(UsageLimit { resets_at_unix_ms });
        }
        let message = text(error, "/message");
        usage_limit(message).map_or_else(|| self.numbers.error(message), AgentOutputChange::Limit)
    }

    fn item(&mut self, item: &Value, ended: bool, line: &str) -> Vec<AgentOutputChange> {
        let id = text(item, "/id").to_owned();
        let mut output = String::new();
        let kind = match text(item, "/type") {
            "agentMessage" => {
                let text = text(item, "/text").to_owned();
                let kind = AgentItemKind::Message { text: text.clone() };
                // Each message replaces the one before: the last one is the answer.
                return vec![
                    AgentOutputChange::Started { id, parent_id: None, kind },
                    AgentOutputChange::Answer(text),
                ];
            }
            "reasoning" => {
                let summary = joined(&item["summary"]);
                let text = if summary.is_empty() { joined(&item["content"]) } else { summary };
                AgentItemKind::Reasoning { text }
            }
            "commandExecution" => {
                text(item, "/aggregatedOutput").clone_into(&mut output);
                AgentItemKind::Command {
                    command: without_shell(text(item, "/command")),
                    exit_code: item["exitCode"].as_i64().and_then(|code| code.try_into().ok()),
                }
            }
            "fileChange" => {
                let changes = item["changes"].as_array().into_iter().flatten();
                AgentItemKind::FileChange {
                    files: changes.map(|change| self.file_change(change)).collect(),
                }
            }
            "mcpToolCall" => {
                let error = text(item, "/error/message");
                output = if error.is_empty() {
                    content(&item["result"]["content"])
                } else {
                    error.to_owned()
                };
                AgentItemKind::McpTool {
                    server: text(item, "/server").to_owned(),
                    tool: text(item, "/tool").to_owned(),
                    query: text(item, "/arguments/query").to_owned(),
                }
            }
            "collabAgentToolCall" => {
                AgentItemKind::Subagent { task: text(item, "/prompt").to_owned() }
            }
            "webSearch" => AgentItemKind::Web { query: text(item, "/query").to_owned() },
            "imageView" => AgentItemKind::FileRead { path: self.tools.path(text(item, "/path")) },
            "dynamicToolCall" => {
                AgentItemKind::Tool { name: text(item, "/tool").to_owned(), subject: String::new() }
            }
            "contextCompaction" => {
                let before = *self.summed_from.get_or_insert(self.in_context.unwrap_or_default());
                let after = self.in_context.filter(|_| ended);
                if ended {
                    self.summed_from = None;
                }
                let before = Some(before).filter(|own| *own > 0);
                AgentItemKind::ContextCompaction { before, after }
            }
            silent if SILENT.contains(&silent) => return Vec::new(),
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

    /// A change comes as a diff, and a file that begins or ends with its whole text.
    fn file_change(&self, change: &Value) -> FileChange {
        let (path, diff) = (self.tools.path(text(change, "/path")), text(change, "/diff"));
        let (kind, lines) = match text(change, "/kind/type") {
            "add" => (FileChangeKind::Created, diff::created(diff)),
            "delete" => (FileChangeKind::Deleted, diff::deleted(diff)),
            _ => (FileChangeKind::Modified, diff::unified(diff)),
        };
        FileChange::with_lines(path, kind, lines)
    }

    fn counted(&mut self, params: &Value) -> Vec<AgentOutputChange> {
        let (total, last) = (&params["tokenUsage"]["total"], &params["tokenUsage"]["last"]);
        self.in_context = number(last, "/totalTokens").or(self.in_context);
        let size = number(params, "/tokenUsage/modelContextWindow");
        let mut changes = vec![AgentOutputChange::Context { used: self.in_context, size }];
        // A thread that goes on first tells how it was.
        let turn = text(params, "/turnId");
        if !turn.is_empty() && self.turn.as_deref() != Some(turn) {
            self.before = Some(total.clone());
            return changes;
        }
        if let Some(usage) = usage(total, self.before.as_ref()) {
            self.usage = usage;
            changes.push(AgentOutputChange::Usage(usage));
        }
        changes
    }

    fn turn_completed(&mut self, turn: &Value) -> Vec<AgentOutputChange> {
        let mut changes = Vec::new();
        if self.usage != AgentUsage::default() {
            changes.push(AgentOutputChange::Usage(AgentUsage { is_final: true, ..self.usage }));
        }
        if text(turn, "/status") == "failed" {
            changes.push(self.failure(&turn["error"]));
        }
        changes
    }
}

impl AgentOutputReader for CodexReader {
    fn read(&mut self, line: &str) -> Vec<AgentOutputChange> {
        let Some(message) = object(line) else { return self.numbers.unknown(line) };
        let params = &message["params"];
        match text(&message, "/method") {
            "item/started" => self.item(&params["item"], false, line),
            "item/completed" => self.item(&params["item"], true, line),
            "item/commandExecution/outputDelta" => vec![AgentOutputChange::Printed {
                id: text(params, "/itemId").to_owned(),
                text: text(params, "/delta").to_owned(),
                whole: false,
            }],
            "turn/plan/updated" => vec![AgentOutputChange::Plan(steps(&params["plan"]))],
            "turn/completed" => self.turn_completed(&params["turn"]),
            "turn/started" => {
                self.turn = Some(text(params, "/turn/id").to_owned());
                Vec::new()
            }
            "thread/tokenUsage/updated" => self.counted(params),
            "account/rateLimits/updated" => {
                self.resets_at_unix_ms = exhausted_until(&params["rateLimits"]);
                Vec::new()
            }
            // The answer to `thread/start` tells the model. The rest of the protocol is about the
            // conversation, and errors that end a turn come again with its end.
            "" if message["id"].is_null() => self.numbers.unknown(line),
            _ => match text(&message, "/result/model") {
                "" => Vec::new(),
                model => vec![AgentOutputChange::Model(model.to_owned())],
            },
        }
    }
}

fn joined(parts: &Value) -> String {
    let parts = parts.as_array().into_iter().flatten().filter_map(Value::as_str);
    parts.collect::<Vec<_>>().join("\n\n")
}

fn steps(plan: &Value) -> Vec<PlanStep> {
    let steps = plan.as_array().into_iter().flatten();
    steps
        .map(|step| PlanStep {
            text: text(step, "/step").to_owned(),
            state: step_state(text(step, "/status")),
        })
        .collect()
}

/// The CLI counts the cache inside the input, and does not tell a cost.
fn usage(total: &Value, before: Option<&Value>) -> Option<AgentUsage> {
    let own = |name: &str| {
        let earlier = before.and_then(|before| number(before, name)).unwrap_or_default();
        number(total, name).map(|all| all.saturating_sub(earlier))
    };
    let cached = own("/cachedInputTokens");
    Some(AgentUsage {
        input_tokens: Some(own("/inputTokens")?.saturating_sub(cached.unwrap_or_default())),
        cached_input_tokens: cached,
        output_tokens: own("/outputTokens"),
        reasoning_tokens: own("/reasoningOutputTokens"),
        ..AgentUsage::default()
    })
}

/// End of the windows that ran out, the last one when both did.
fn exhausted_until(limits: &Value) -> Option<u64> {
    let windows = ["primary", "secondary"].map(|name| &limits[name]);
    let out = windows.into_iter().filter(|own| number(own, "/usedPercent") >= Some(100));
    out.filter_map(|own| number(own, "/resetsAt")).max().map(|own| own.saturating_mul(1_000))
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
