//! Agent Client Protocol: what an agent tells about its session.

use std::collections::{HashMap, HashSet};

use domain::{
    AgentItemKind, AgentItemState, AgentOutputChange, AgentUsage, FileChange, FileChangeKind,
};
use serde_json::{Map, Value, json};

use super::diff::{created, deleted, replaced};
use super::json::{Numbering, number, text};
use super::open_code::{ended_well, with_result};
use super::tools::{ToolCall, ToolNames, plan};
use super::usage_limit::usage_limit;

/// How the CLIs word a refusal of their own rules.
const REFUSALS: [&str; 4] =
    ["rejected permission", "prevents you from using", "denied by policy", "canceled by the user"];

/// The text that is coming, in pieces.
struct Coming {
    reasoning: bool,
    /// Id of the CLI, when it has one.
    message: String,
    id: String,
}

pub struct AcpReader {
    tools: ToolNames,
    numbers: Numbering,
    coming: Option<Coming>,
    /// What is known of each call. An update only tells what changed.
    calls: HashMap<String, Map<String, Value>>,
    usage: AgentUsage,
    /// What the session cost before this run. The CLI tells the cost of all of it.
    cost_before: f64,
}

impl AcpReader {
    pub fn new(tools: ToolNames) -> Self {
        Self {
            tools,
            numbers: Numbering::default(),
            coming: None,
            calls: HashMap::new(),
            usage: AgentUsage::default(),
            cost_before: 0.0,
        }
    }

    /// Goes on with a session that already cost this much.
    pub const fn after(&mut self, cost_usd: f64) {
        self.cost_before = cost_usd;
    }

    pub fn unknown(&mut self, line: &str) -> Vec<AgentOutputChange> {
        self.numbers.unknown(line)
    }

    /// The session as it began.
    pub fn session(told: &Value) -> Vec<AgentOutputChange> {
        let options = told["configOptions"].as_array().into_iter().flatten();
        let option = options.clone().find(|own| own["id"] == json!("model"));
        let model = option
            .map_or_else(|| text(told, "/models/currentModelId"), |own| text(own, "/currentValue"));
        if model.is_empty() { Vec::new() } else { vec![AgentOutputChange::Model(model.to_owned())] }
    }

    /// The end of the turn.
    pub fn turn(&mut self, told: &Value) -> Vec<AgentOutputChange> {
        let mut changes = Vec::new();
        let usage = &told["usage"];
        if let Some(input) = number(usage, "/inputTokens") {
            let cached = number(usage, "/cachedReadTokens");
            let output = number(usage, "/outputTokens");
            let thought = number(usage, "/thoughtTokens");
            // Some count the cache inside the input, and others beside it.
            let beside = input + output.unwrap_or_default() + thought.unwrap_or_default();
            let inside = number(usage, "/totalTokens").is_some_and(|total| total <= beside);
            let cache = if inside { cached.unwrap_or_default() } else { 0 };
            self.usage = AgentUsage {
                input_tokens: Some(input.saturating_sub(cache)),
                cached_input_tokens: cached,
                output_tokens: output,
                reasoning_tokens: thought,
                cost_usd: self.usage.cost_usd,
                // OpenCode only tells the last step.
                is_final: false,
            };
            changes.push(AgentOutputChange::Usage(self.usage));
        }
        match text(told, "/stopReason") {
            "end_turn" => {}
            reason => changes.push(self.numbers.error(reason)),
        }
        changes
    }

    /// Why the CLI could not go on.
    pub fn failure(&mut self, error: &Value) -> AgentOutputChange {
        let told = text(error, "/message");
        // Gemini passes the answer of its service on as it came.
        let inner: Value = serde_json::from_str(told).unwrap_or_default();
        let message = match text(&inner, "/error/message") {
            "" => told,
            own => own,
        };
        usage_limit(message).map_or_else(|| self.numbers.error(message), AgentOutputChange::Limit)
    }

    /// Name and kind of the call that asks for a permission.
    pub fn asked(&mut self, call: &Value) -> (String, AgentItemKind) {
        self.coming = None;
        let known = self.learn(call);
        let kind = match self.kind(&known) {
            ToolCall::Item(kind) => kind,
            ToolCall::Plan(_) => AgentItemKind::Tool { name: name(&known), subject: String::new() },
        };
        (name(&known), kind)
    }

    /// News of the session. `refused` are the calls that got a no.
    pub fn update(&mut self, update: &Value, refused: &HashSet<String>) -> Vec<AgentOutputChange> {
        match text(update, "/sessionUpdate") {
            "agent_message_chunk" => self.piece(update, false),
            "agent_thought_chunk" => self.piece(update, true),
            "tool_call" | "tool_call_update" => {
                self.coming = None;
                self.call(update, refused)
            }
            "plan" => vec![AgentOutputChange::Plan(plan(&update["entries"]))],
            // Tokens come at the end of the turn. This one counts the context, and the money.
            "usage_update" => {
                let cost = update["cost"]["amount"].as_f64();
                let cost = cost.map(|all| (all - self.cost_before).max(0.0));
                let dollars = text(update, "/cost/currency") == "USD";
                self.usage.cost_usd = cost.filter(|_| dollars).or(self.usage.cost_usd);
                let (used, size) = (number(update, "/used"), number(update, "/size"));
                vec![AgentOutputChange::Context { used, size }]
            }
            // Commands and settings that a person could pick in the CLI.
            _ => Vec::new(),
        }
    }

    fn piece(&mut self, update: &Value, reasoning: bool) -> Vec<AgentOutputChange> {
        let (own, message) = (text(update, "/content/text"), text(update, "/messageId"));
        if own.is_empty() {
            return Vec::new();
        }
        let goes_on = |coming: &Coming| coming.reasoning == reasoning && coming.message == message;
        if !self.coming.as_ref().is_some_and(goes_on) {
            let id = self.numbers.next("text");
            self.coming = Some(Coming { reasoning, message: message.to_owned(), id });
        }
        let id = self.coming.as_ref().map(|coming| coming.id.clone()).unwrap_or_default();
        vec![AgentOutputChange::Appended { id, reasoning, text: own.to_owned() }]
    }

    fn call(&mut self, update: &Value, refused: &HashSet<String>) -> Vec<AgentOutputChange> {
        let known = self.learn(update);
        let id = text(update, "/toolCallId").to_owned();
        let status = known.get("status").and_then(Value::as_str).unwrap_or_default();
        // It has not even said what it will do.
        if status == "pending" {
            return Vec::new();
        }
        let kind = match self.kind(&known) {
            ToolCall::Plan(steps) => return vec![AgentOutputChange::Plan(steps)],
            ToolCall::Item(kind) => with_result(kind, &known["rawOutput"]["metadata"]),
        };
        let output = words(&known["content"]);
        let declined = REFUSALS.iter().any(|own| output.contains(own));
        let state = match status {
            "completed" => ended_well(&kind),
            // What the CLI tells the agent about a decision is not for the person.
            "failed" if refused.contains(&id) => {
                let (state, output) = (AgentItemState::Declined, String::new());
                return vec![AgentOutputChange::Finished { id, state, kind: Some(kind), output }];
            }
            "failed" if declined => AgentItemState::Declined,
            "failed" => AgentItemState::Failed,
            _ => {
                // Gemini explains the command where OpenCode puts what it printed.
                let prints = matches!(kind, AgentItemKind::Command { .. })
                    && known["rawInput"]["command"].is_string()
                    && !output.is_empty();
                let printed =
                    AgentOutputChange::Printed { id: id.clone(), text: output, whole: true };
                let mut changes = vec![AgentOutputChange::Started { id, parent_id: None, kind }];
                changes.extend(prints.then_some(printed));
                return changes;
            }
        };
        self.calls.remove(&id);
        vec![AgentOutputChange::Finished { id, state, kind: Some(kind), output }]
    }

    /// Puts what an update tells with what was known of its call.
    fn learn(&mut self, update: &Value) -> Map<String, Value> {
        let known = self.calls.entry(text(update, "/toolCallId").to_owned()).or_default();
        for key in ["content", "rawInput", "rawOutput", "locations", "kind", "status", "title"] {
            known.entry(key).or_insert(Value::Null);
        }
        // The first title of OpenCode is the name of the tool; the next ones say what it does.
        // Gemini puts the name in the id.
        if !known.contains_key("name") {
            let id = text(update, "/toolCallId").split_once("__").map(|(name, _)| name);
            let own = id.unwrap_or_else(|| text(update, "/title"));
            known.insert("name".to_owned(), json!(own));
        }
        let news = update.as_object().into_iter().flatten().filter(|(_, own)| !own.is_null());
        for (key, own) in news {
            if key == "content" {
                // The lines of a change stay after the CLI tells how it went.
                let lines = |own: &&Value| own["type"] == json!("diff");
                let had = known["content"].as_array().into_iter().flatten().filter(lines);
                let new = own.as_array().into_iter().flatten();
                let kept: Vec<_> = if new.clone().any(|own| lines(&own)) {
                    new.cloned().collect()
                } else {
                    had.chain(new).cloned().collect()
                };
                known.insert(key.clone(), Value::Array(kept));
            } else {
                known.insert(key.clone(), own.clone());
            }
        }
        known.clone()
    }

    fn kind(&self, known: &Map<String, Value>) -> ToolCall {
        let get = |key: &str| known.get(key).and_then(Value::as_str).unwrap_or_default();
        let (name, title) = (name(known), get("title").to_owned());
        let own = self.tools.call(&name, &known["rawInput"]);
        let told = known["rawInput"].as_object().is_some_and(|input| !input.is_empty());
        ToolCall::Item(match own {
            ToolCall::Plan(steps) if told => return ToolCall::Plan(steps),
            ToolCall::Item(kind @ AgentItemKind::McpTool { .. }) => kind,
            ToolCall::Item(kind) if told && !matches!(kind, AgentItemKind::Tool { .. }) => kind,
            // Without arguments the title says the most.
            ToolCall::Item(AgentItemKind::Web { .. }) => AgentItemKind::Web { query: title },
            ToolCall::Item(AgentItemKind::Subagent { .. }) => {
                AgentItemKind::Subagent { task: title }
            }
            _ => match get("kind") {
                "read" => AgentItemKind::FileRead { path: self.place(known).unwrap_or(title) },
                "edit" | "delete" | "move" => {
                    AgentItemKind::FileChange { files: self.files(known) }
                }
                "search" => AgentItemKind::Search { query: title },
                "fetch" => AgentItemKind::Web { query: title },
                "execute" => {
                    let command = text(&known["rawInput"], "/command");
                    let command = if command.is_empty() { title } else { command.to_owned() };
                    AgentItemKind::Command { command, exit_code: None }
                }
                _ => {
                    let subject = if title == name { String::new() } else { title };
                    AgentItemKind::Tool { name, subject }
                }
            },
        })
    }

    fn place(&self, known: &Map<String, Value>) -> Option<String> {
        let path = known["locations"].as_array()?.first()?["path"].as_str()?;
        Some(self.tools.path(path))
    }

    fn files(&self, known: &Map<String, Value>) -> Vec<FileChange> {
        let deletes = known["kind"] == json!("delete");
        let blocks = known["content"].as_array().into_iter().flatten();
        let changed: Vec<_> = blocks
            .filter(|own| own["type"] == json!("diff"))
            .map(|own| {
                let (old, new) = (text(own, "/oldText"), text(own, "/newText"));
                let (kind, lines) = if deletes {
                    (FileChangeKind::Deleted, deleted(old))
                } else if old.is_empty() {
                    (FileChangeKind::Created, created(new))
                } else {
                    (FileChangeKind::Modified, replaced(old, new))
                };
                FileChange::with_lines(self.tools.path(text(own, "/path")), kind, lines)
            })
            .collect();
        if !changed.is_empty() {
            return changed;
        }
        let kind = if deletes { FileChangeKind::Deleted } else { FileChangeKind::Modified };
        let place = self.place(known).into_iter();
        place.map(|path| FileChange::named(path, kind)).collect()
    }
}

fn name(known: &Map<String, Value>) -> String {
    known.get("name").and_then(Value::as_str).unwrap_or_default().to_owned()
}

/// Text of the blocks of a result.
fn words(content: &Value) -> String {
    let blocks = content.as_array().into_iter().flatten();
    let texts = blocks.map(|block| text(block, "/content/text")).filter(|own| !own.is_empty());
    texts.collect::<Vec<_>>().join("\n")
}
