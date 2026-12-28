//! Cursor: `--output-format stream-json`.

use domain::{
    AgentItemKind, AgentItemState, AgentOutputChange, AgentUsage, FileChange, FileChangeKind,
};
use serde_json::{Map, Value};

use super::AgentOutputReader;
use super::diff::unified;
use super::json::{Numbering, content, number, object, text};
use super::tools::{ToolCall, ToolNames, plan};
use super::usage_limit::usage_limit;

const REFUSALS: [&str; 3] = ["rejected", "permissionDenied", "writePermissionDenied"];

pub struct CursorCliReader {
    tools: ToolNames,
    numbers: Numbering,
    thought: Option<String>,
}

impl CursorCliReader {
    pub fn new(tools: ToolNames) -> Self {
        Self { tools, numbers: Numbering::default(), thought: None }
    }

    /// The name of the tool is the only key of the call: `{ "readToolCall": { args, result } }`.
    fn tool(&self, call: &Map<String, Value>, ended: bool, id: &str) -> Option<AgentOutputChange> {
        let (key, body) =
            call.iter().find(|(key, _)| key.ends_with("ToolCall") || *key == "function")?;
        let (args, result) = (&body["args"], &body["result"]);
        let kind = match key.as_str() {
            "updateTodosToolCall" => {
                return Some(AgentOutputChange::Plan(plan(&args["todos"])));
            }
            "function" => {
                let input = object(text(body, "/arguments")).unwrap_or_default();
                self.named(text(body, "/name"), &input)
            }
            "mcpToolCall" => AgentItemKind::McpTool {
                server: text(args, "/providerIdentifier").to_owned(),
                tool: text(args, "/toolName").to_owned(),
                query: text(args, "/args/query").to_owned(),
            },
            "deleteToolCall" => AgentItemKind::FileChange {
                files: vec![FileChange::named(
                    self.tools.path(text(args, "/path")),
                    FileChangeKind::Deleted,
                )],
            },
            "writeToolCall" => {
                let input =
                    serde_json::json!({ "path": args["path"], "content": args["fileText"] });
                self.named("write", &input)
            }
            "editToolCall" => AgentItemKind::FileChange { files: vec![self.edited(args, result)] },
            "globToolCall" => {
                AgentItemKind::Search { query: text(args, "/globPattern").to_owned() }
            }
            "webSearchToolCall" => {
                AgentItemKind::Web { query: text(args, "/searchTerm").to_owned() }
            }
            "semSearchToolCall" => AgentItemKind::Search { query: text(args, "/query").to_owned() },
            other => self.named(other.trim_end_matches("ToolCall"), args),
        };
        if !ended {
            return Some(AgentOutputChange::Started { id: id.to_owned(), parent_id: None, kind });
        }
        let (outcome, told) = result
            .as_object()
            .and_then(|own| own.iter().next())
            .map_or(("success", &Value::Null), |(name, told)| (name.as_str(), told));
        let state = match outcome {
            "success" => AgentItemState::Completed,
            refused if REFUSALS.contains(&refused) => AgentItemState::Declined,
            _ => AgentItemState::Failed,
        };
        let (kind, output) = match kind {
            AgentItemKind::Command { command, .. } => {
                let exit_code = told["exitCode"].as_i64().and_then(|code| code.try_into().ok());
                let parts = [text(told, "/stdout"), text(told, "/stderr"), text(told, "/reason")];
                let output: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
                (AgentItemKind::Command { command, exit_code }, output.join("\n"))
            }
            other if told["content"].is_null() => (other, text(told, "/reason").to_owned()),
            other => (other, content(&told["content"])),
        };
        Some(AgentOutputChange::Finished { id: id.to_owned(), state, kind: Some(kind), output })
    }

    fn named(&self, name: &str, input: &Value) -> AgentItemKind {
        match self.tools.call(name, input) {
            ToolCall::Item(kind) => kind,
            ToolCall::Plan(_) => {
                AgentItemKind::Tool { name: name.to_owned(), subject: String::new() }
            }
        }
    }

    fn edited(&self, args: &Value, result: &Value) -> FileChange {
        let path = self.tools.path(text(args, "/path"));
        let told = &result["success"];
        let lines = unified(text(told, "/diffString"));
        if !lines.is_empty() {
            return FileChange::with_lines(path, FileChangeKind::Modified, lines);
        }
        let count = |name| number(told, name).and_then(|own| u32::try_from(own).ok());
        FileChange {
            added: count("/linesAdded"),
            removed: count("/linesRemoved"),
            ..FileChange::named(path, FileChangeKind::Modified)
        }
    }

    fn result(&mut self, event: &Value) -> Vec<AgentOutputChange> {
        let answer = text(event, "/result");
        let mut changes = Vec::new();
        if let Some(output) = number(event, "/usage/outputTokens") {
            changes.push(AgentOutputChange::Usage(AgentUsage {
                input_tokens: number(event, "/usage/inputTokens"),
                cached_input_tokens: number(event, "/usage/cacheReadTokens"),
                output_tokens: Some(output),
                is_final: true,
                ..AgentUsage::default()
            }));
        }
        if event["is_error"].as_bool().unwrap_or(false) {
            let limit = usage_limit(answer).map(AgentOutputChange::Limit);
            changes.push(limit.unwrap_or_else(|| self.numbers.error(answer)));
        } else {
            changes.push(AgentOutputChange::Answer(answer.to_owned()));
        }
        changes
    }
}

impl AgentOutputReader for CursorCliReader {
    fn read(&mut self, line: &str) -> Vec<AgentOutputChange> {
        let Some(event) = object(line) else { return self.numbers.unknown(line) };
        let kind = text(&event, "/type");
        if kind == "thinking" {
            let text = text(&event, "/text");
            if text.is_empty() {
                return Vec::new();
            }
            let id = self.thought.get_or_insert_with(|| self.numbers.next("thought")).clone();
            return vec![AgentOutputChange::Appended {
                id,
                reasoning: true,
                text: text.to_owned(),
            }];
        }
        self.thought = None;
        match kind {
            "system" => match text(&event, "/model") {
                "" => Vec::new(),
                model => vec![AgentOutputChange::Model(model.to_owned())],
            },
            "assistant" => {
                let text = content(&event["message"]["content"]);
                if text.trim().is_empty() {
                    return Vec::new();
                }
                vec![AgentOutputChange::Started {
                    id: self.numbers.next("text"),
                    parent_id: None,
                    kind: AgentItemKind::Message { text },
                }]
            }
            "tool_call" => {
                let ended = text(&event, "/subtype") == "completed";
                let known = event["tool_call"]
                    .as_object()
                    .and_then(|call| self.tool(call, ended, text(&event, "/call_id")));
                known.map_or_else(|| self.numbers.unknown(line), |change| vec![change])
            }
            "result" => self.result(&event),
            // The prompt again, or a connection that dropped and came back.
            "user" | "connection" | "retry" | "status" => Vec::new(),
            _ => self.numbers.unknown(line),
        }
    }
}
