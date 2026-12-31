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
const SILENT: [&str; 7] = [
    "stream_event",
    "control_request",
    "control_response",
    "control_cancel_request",
    "keep_alive",
    "active_goal",
    "autocompact_state",
];
/// How the CLI words a refusal inside the answer of a tool.
const REFUSALS: [&str; 4] = [
    "requested permissions to",
    "has been denied",
    "requires approval",
    "is disabled for this session",
];

/// What a call does to the list of the agent.
enum PlanCall {
    Replace(Vec<PlanStep>),
    Add(String),
    /// By its number, from one on.
    Move(usize, PlanStepState),
}

pub struct ClaudeCodeReader {
    tools: ToolNames,
    numbers: Numbering,
    calls: HashMap<String, AgentItemKind>,
    /// The list of the agent, and the calls that would change it.
    steps: Vec<PlanStep>,
    plan_calls: HashMap<String, PlanCall>,
    /// Calls whose end a person already decided.
    decided: HashMap<String, AgentItemState>,
    /// Usage of the messages that ended, and of the one that is coming, with its id.
    usage: (AgentUsage, String, AgentUsage),
    /// Model that answers.
    model: String,
    /// What the session cost before this run. The CLI tells the cost of all of it.
    cost_before: f64,
}

impl ClaudeCodeReader {
    pub fn new(tools: ToolNames) -> Self {
        Self {
            tools,
            numbers: Numbering::default(),
            calls: HashMap::new(),
            steps: Vec::new(),
            plan_calls: HashMap::new(),
            decided: HashMap::new(),
            usage: (AgentUsage::default(), String::new(), AgentUsage::default()),
            model: String::new(),
            cost_before: 0.0,
        }
    }

    /// Goes on with a session that already cost this much.
    #[must_use]
    pub const fn after(mut self, cost_usd: f64) -> Self {
        self.cost_before = cost_usd;
        self
    }

    /// What a call of a tool is.
    pub fn kind_of(&self, name: &str, input: &Value) -> AgentItemKind {
        match self.tools.call(name, input) {
            ToolCall::Item(kind) => kind,
            ToolCall::Plan(_) => {
                AgentItemKind::Tool { name: name.to_owned(), subject: String::new() }
            }
        }
    }

    /// A person decided how a call ends. What the CLI tells the agent about it is not for people.
    pub fn decide(&mut self, id: &str, state: AgentItemState) {
        self.decided.insert(id.to_owned(), state);
    }

    fn assistant(&mut self, event: &Value) -> Vec<AgentOutputChange> {
        let parent = event["parent_tool_use_id"].as_str().map(str::to_owned);
        let mut changes = Vec::new();
        if parent.is_none() {
            let model = text(event, "/message/model");
            // The CLI answers by itself, for a limit for example, under the name `<synthetic>`.
            if !model.is_empty() && !model.starts_with('<') {
                model.clone_into(&mut self.model);
                changes.push(AgentOutputChange::Model(model.to_owned()));
                let size = number(&event["modelUsage"][model], "/contextWindow")
                    .or_else(|| number(&event["message"]["usage"], "/contextWindow"));
                changes.extend(context(&event["message"]["usage"], size));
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
        let planned = match name {
            "TaskCreate" => PlanCall::Add(text(input, "/subject").to_owned()),
            "TaskUpdate" => PlanCall::Move(
                text(input, "/taskId").parse().ok()?,
                step_state(input["status"].as_str()?),
            ),
            _ => match self.tools.call(name, input) {
                ToolCall::Plan(steps) => PlanCall::Replace(steps),
                ToolCall::Item(kind) => {
                    self.calls.insert(id.to_owned(), kind.clone());
                    return Some(AgentOutputChange::Started { id: id.to_owned(), parent_id, kind });
                }
            },
        };
        // The list of a subagent is its own business.
        if parent_id.is_none() {
            self.plan_calls.insert(id.to_owned(), planned);
        }
        None
    }

    /// The list changes when the CLI says so: some sessions do not offer these tools, and the agent
    /// may try them anyway.
    fn planned(&mut self, call: PlanCall) -> Option<AgentOutputChange> {
        match call {
            PlanCall::Replace(steps) => self.steps = steps,
            PlanCall::Add(text) => {
                self.steps.push(PlanStep { text, state: PlanStepState::Pending });
            }
            PlanCall::Move(number, state) => {
                self.steps.get_mut(number.checked_sub(1)?)?.state = state;
            }
        }
        Some(AgentOutputChange::Plan(self.steps.clone()))
    }

    fn tool_results(&mut self, event: &Value) -> Vec<AgentOutputChange> {
        let blocks = event["message"]["content"].as_array().into_iter().flatten();
        blocks
            .filter(|block| text(block, "/type") == "tool_result")
            .filter_map(|block| {
                let id = text(block, "/tool_use_id");
                if let Some(call) = self.plan_calls.remove(id) {
                    let worked = !block["is_error"].as_bool().unwrap_or(false);
                    return worked.then(|| self.planned(call)).flatten();
                }
                let kind = self.calls.remove(id)?;
                let output = content(&block["content"]);
                if let Some(state) = self.decided.remove(id) {
                    let (id, output) = (id.to_owned(), String::new());
                    return Some(AgentOutputChange::Finished { id, state, kind: None, output });
                }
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
            cost_usd: event["total_cost_usd"].as_f64().map(|all| (all - self.cost_before).max(0.0)),
            is_final: true,
            ..tokens(&event["usage"]).unwrap_or_default()
        };
        changes.push(AgentOutputChange::Usage(usage));
        let models = &event["modelUsage"];
        // Subagents may use other models, with windows of their own.
        if let Some(size) = number(&models[&self.model], "/contextWindow") {
            changes.push(AgentOutputChange::Context { used: None, size: Some(size) });
        }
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
                let told = &event["compact_metadata"];
                let (before, after) = (number(told, "/pre_tokens"), number(told, "/post_tokens"));
                vec![
                    AgentOutputChange::Started {
                        id: self.numbers.next("compaction"),
                        parent_id: None,
                        kind: AgentItemKind::ContextCompaction { before, after },
                    },
                    AgentOutputChange::Context { used: after, size: None },
                ]
            }
            "system" if text(&event, "/subtype") == "permission_denied" => {
                vec![AgentOutputChange::Finished {
                    id: text(&event, "/tool_use_id").to_owned(),
                    state: AgentItemState::Declined,
                    kind: None,
                    output: String::new(),
                }]
            }
            "system" => match text(&event, "/model") {
                "" => Vec::new(),
                model => {
                    model.clone_into(&mut self.model);
                    vec![
                        AgentOutputChange::Model(model.to_owned()),
                        AgentOutputChange::Session {
                            id: text(&event, "/session_id").to_owned(),
                            sums_up: true,
                        },
                    ]
                }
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

/// What the model read for an answer, and the answer, are in its memory now.
fn context(usage: &Value, size: Option<u64>) -> Option<AgentOutputChange> {
    let own = tokens(usage)?;
    let all = [own.input_tokens, own.cached_input_tokens, own.output_tokens];
    let used = all.into_iter().flatten().sum();
    Some(AgentOutputChange::Context { used: Some(used), size })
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
