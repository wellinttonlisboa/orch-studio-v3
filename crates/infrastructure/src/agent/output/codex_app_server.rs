//! Codex: `codex app-server`, the protocol that waits for a person.

use domain::{AgentOutputChange, AgentUsage, PlanStep, UsageLimit};
use serde_json::{Map, Value, json};

use super::AgentOutputReader;
use super::codex_cli::CodexCliReader;
use super::json::{content, number, object, text};
use super::tools::{ToolNames, step_state};

/// Things of the protocol that are not work of the agent.
const SILENT: [&str; 5] =
    ["userMessage", "hookPrompt", "functionCallOutput", "sleep", "subAgentActivity"];

/// Reads the same items as `codex exec --json`, which this protocol spells in another way.
pub struct CodexAppServerReader {
    items: CodexCliReader,
    usage: AgentUsage,
    /// When the plan is available again, once it runs out.
    resets_at_unix_ms: Option<u64>,
}

impl CodexAppServerReader {
    pub fn new(tools: ToolNames) -> Self {
        Self {
            items: CodexCliReader::new(tools),
            usage: AgentUsage::default(),
            resets_at_unix_ms: None,
        }
    }

    /// Why a turn failed.
    pub fn failure(&mut self, error: &Value) -> AgentOutputChange {
        if error["codexErrorInfo"] == json!("usageLimitExceeded") {
            let resets_at_unix_ms = self.resets_at_unix_ms;
            return AgentOutputChange::Limit(UsageLimit { resets_at_unix_ms });
        }
        self.items.failure(text(error, "/message"))
    }

    fn item(&mut self, item: &Value, ended: bool, line: &str) -> Vec<AgentOutputChange> {
        let kind = text(item, "/type");
        if SILENT.contains(&kind) {
            return Vec::new();
        }
        self.items.item(&as_exec_item(item), ended, line)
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

impl AgentOutputReader for CodexAppServerReader {
    fn read(&mut self, line: &str) -> Vec<AgentOutputChange> {
        let Some(message) = object(line) else { return self.items.read(line) };
        let params = &message["params"];
        match text(&message, "/method") {
            "item/started" => self.item(&params["item"], false, line),
            "item/completed" => self.item(&params["item"], true, line),
            "turn/plan/updated" => vec![AgentOutputChange::Plan(steps(&params["plan"]))],
            "turn/completed" => self.turn_completed(&params["turn"]),
            "thread/tokenUsage/updated" => match usage(&params["tokenUsage"]["total"]) {
                Some(usage) => {
                    self.usage = usage;
                    vec![AgentOutputChange::Usage(usage)]
                }
                None => Vec::new(),
            },
            "account/rateLimits/updated" => {
                self.resets_at_unix_ms = exhausted_until(&params["rateLimits"]);
                Vec::new()
            }
            // The answer to `thread/start` tells the model. The rest of the protocol is about the
            // conversation, and errors that end a turn come again with its end.
            _ => match text(&message, "/result/model") {
                "" => Vec::new(),
                model => vec![AgentOutputChange::Model(model.to_owned())],
            },
        }
    }
}

/// `commandExecution` with `aggregatedOutput` is `command_execution` with `aggregated_output`.
fn as_exec_item(item: &Value) -> Value {
    let mut own: Map<String, Value> = item
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, value)| (snake(key), value.clone()))
        .collect();
    let kind = match text(item, "/type") {
        "dynamicToolCall" => "tool_call".to_owned(),
        "collabAgentToolCall" => "collab_tool_call".to_owned(),
        other => snake(other),
    };
    if kind == "reasoning" {
        let parts = |name: &str| {
            content(&json!(item[name].as_array().map(|parts| {
                let texts = parts.iter().filter_map(Value::as_str);
                texts.collect::<Vec<_>>().join("\n\n")
            })))
        };
        let summary = parts("summary");
        own.insert(
            "text".to_owned(),
            json!(if summary.is_empty() { parts("content") } else { summary }),
        );
    }
    own.insert("type".to_owned(), json!(kind));
    Value::Object(own)
}

fn snake(name: &str) -> String {
    let mut own = String::with_capacity(name.len() + 4);
    for letter in name.chars() {
        if letter.is_ascii_uppercase() {
            own.push('_');
        }
        own.push(letter.to_ascii_lowercase());
    }
    own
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
fn usage(total: &Value) -> Option<AgentUsage> {
    let cached = number(total, "/cachedInputTokens");
    Some(AgentUsage {
        input_tokens: Some(
            number(total, "/inputTokens")?.saturating_sub(cached.unwrap_or_default()),
        ),
        cached_input_tokens: cached,
        output_tokens: number(total, "/outputTokens"),
        reasoning_tokens: number(total, "/reasoningOutputTokens"),
        ..AgentUsage::default()
    })
}

/// End of the windows that ran out, the last one when both did.
fn exhausted_until(limits: &Value) -> Option<u64> {
    let windows = ["primary", "secondary"].map(|name| &limits[name]);
    let out = windows.into_iter().filter(|own| number(own, "/usedPercent") >= Some(100));
    out.filter_map(|own| number(own, "/resetsAt")).max().map(|own| own.saturating_mul(1_000))
}
