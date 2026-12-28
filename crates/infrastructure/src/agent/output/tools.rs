//! Tools of the CLIs that name them alike.

use std::path::{Path, PathBuf};

use domain::{
    AgentItemKind, AskedOption, AskedQuestion, FileChange, FileChangeKind, PlanStep, PlanStepState,
};
use serde_json::Value;

use super::diff::{created, replaced};

/// Arguments that say what a tool works on, the most telling first.
const SUBJECTS: [&str; 10] = [
    "description",
    "query",
    "pattern",
    "url",
    "host",
    "file_path",
    "filePath",
    "path",
    "command",
    "name",
];

/// What a call of a tool means.
pub(super) enum ToolCall {
    Item(AgentItemKind),
    Plan(Vec<PlanStep>),
}

/// Turns the name and the arguments of a tool into an item.
pub struct ToolNames {
    folder: PathBuf,
    servers: Vec<String>,
}

impl ToolNames {
    /// `servers` are the MCP servers of the run: some CLIs hide them inside the name of the tool.
    #[must_use]
    pub fn new(folder: &Path, servers: Vec<String>) -> Self {
        Self { folder: folder.to_owned(), servers }
    }

    pub(super) fn call(&self, name: &str, input: &Value) -> ToolCall {
        let argument = |names: &[&str]| -> String {
            let mut found = names.iter().filter_map(|name| input[*name].as_str());
            found.find(|text| !text.is_empty()).unwrap_or_default().to_owned()
        };
        let path = || self.path(&argument(&["file_path", "filePath", "absolute_path", "path"]));
        let known = name.to_lowercase().replace(['_', '-'], "");
        ToolCall::Item(match known.as_str() {
            "bash" | "shell" | "powershell" | "runshellcommand" => {
                AgentItemKind::Command { command: argument(&["command", "cmd"]), exit_code: None }
            }
            "read" | "readfile" | "notebookread" => AgentItemKind::FileRead { path: path() },
            "write" | "writefile" => AgentItemKind::FileChange {
                files: vec![FileChange::with_lines(
                    path(),
                    FileChangeKind::Created,
                    created(&argument(&["content"])),
                )],
            },
            "edit" | "replace" | "multiedit" | "notebookedit" => {
                AgentItemKind::FileChange { files: vec![edited(path(), input)] }
            }
            "grep" | "glob" | "grepsearch" | "searchfilecontent" | "codesearch" | "list" | "ls"
            | "listdirectory" => {
                AgentItemKind::Search { query: argument(&["pattern", "query", "path", "dir_path"]) }
            }
            "websearch" | "googlewebsearch" | "webfetch" => {
                AgentItemKind::Web { query: argument(&["query", "url", "prompt"]) }
            }
            "task" | "agent" | "delegatetoagent" | "invokeagent" => {
                AgentItemKind::Subagent { task: argument(&["description", "prompt", "objective"]) }
            }
            "askuserquestion" | "askuser" | "question" => AgentItemKind::Question {
                texts: questions(input).into_iter().map(|own| own.text).collect(),
            },
            "todowrite" | "writetodos" => return ToolCall::Plan(plan(&input["todos"])),
            _ => self.other(name, argument(&SUBJECTS), argument(&["query"])),
        })
    }

    /// A tool of a server, whatever way the CLI puts both names together.
    fn other(&self, name: &str, subject: String, query: String) -> AgentItemKind {
        let tool = |server: &str, tool: &str| AgentItemKind::McpTool {
            server: server.to_owned(),
            tool: tool.to_owned(),
            query: query.clone(),
        };
        if let Some((server, own)) = name.strip_prefix("mcp__").and_then(|own| own.split_once("__"))
        {
            return tool(server, own);
        }
        let plain = name.strip_prefix("mcp_").unwrap_or(name);
        for server in &self.servers {
            let own = plain.strip_prefix(server.as_str()).and_then(|own| own.strip_prefix('_'));
            if let Some(own) = own {
                return tool(server, own);
            }
        }
        AgentItemKind::Tool { name: name.to_owned(), subject }
    }

    /// A path as the person knows it: from the working folder on.
    pub(super) fn path(&self, path: &str) -> String {
        Path::new(path)
            .strip_prefix(&self.folder)
            .map_or_else(|_| path.to_owned(), |own| own.to_string_lossy().into_owned())
    }
}

/// One replacement, or a list of them, in a file.
fn edited(path: String, input: &Value) -> FileChange {
    let one = |edit: &Value| {
        let text = |names: [&str; 2]| {
            names.iter().find_map(|name| edit[*name].as_str()).unwrap_or_default().to_owned()
        };
        replaced(&text(["old_string", "oldString"]), &text(["new_string", "newString"]))
    };
    let edits = input["edits"].as_array();
    let lines = edits.map_or_else(|| one(input), |edits| edits.iter().flat_map(one).collect());
    FileChange::with_lines(path, FileChangeKind::Modified, lines)
}

/// Questions of a tool that asks. Without an id of their own they go by their place.
pub fn questions(input: &Value) -> Vec<AskedQuestion> {
    let own = |value: &Value, name: &str| value[name].as_str().unwrap_or_default().to_owned();
    let questions = input["questions"].as_array().into_iter().flatten().enumerate();
    questions
        .map(|(place, question)| AskedQuestion {
            id: question["id"].as_str().map_or_else(|| place.to_string(), str::to_owned),
            text: own(question, "question"),
            options: question["options"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|option| AskedOption {
                    label: own(option, "label"),
                    description: own(option, "description"),
                })
                .collect(),
            picks_many: question["multiSelect"].as_bool().unwrap_or(false),
        })
        .collect()
}

/// The steps of a to-do list.
pub(super) fn plan(todos: &Value) -> Vec<PlanStep> {
    let steps = todos.as_array().into_iter().flatten();
    steps
        .map(|step| PlanStep {
            text: ["content", "description", "text"]
                .iter()
                .find_map(|name| step[*name].as_str())
                .unwrap_or_default()
                .to_owned(),
            state: step_state(step["status"].as_str().unwrap_or_default()),
        })
        .collect()
}

pub(super) fn step_state(status: &str) -> PlanStepState {
    let status = status.to_lowercase();
    if status.contains("progress") {
        PlanStepState::InProgress
    } else if status.contains("complete") || status.contains("cancel") {
        PlanStepState::Completed
    } else {
        PlanStepState::Pending
    }
}
