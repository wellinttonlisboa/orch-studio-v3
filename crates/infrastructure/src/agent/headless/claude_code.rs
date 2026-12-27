//! Claude Code: `claude -p`. With a person around, permissions and questions come through it too.

use std::path::Path;

use application::shared::ports::PortError;
use domain::{AgentTask, McpTransport, PermissionCeiling};
use serde_json::json;

use super::headless_invocation::{args, push_model};
use super::mcp_entry::plain_name;
use super::{Conversation, HeadlessCli, HeadlessInvocation, RunFiles, mcp_entry};
use crate::agent::dialogue::ClaudeCodeDialogue;
use crate::agent::output::{AgentOutputReader, ClaudeCodeReader, ToolNames};

/// Shell commands run without asking, but only inside the operating system sandbox: they write to
/// the project alone and have no direct network. Where the sandbox is missing they stay refused.
const SANDBOXED_COMMANDS: &str = r#"{"sandbox":{"enabled":true,"autoAllowBashIfSandboxed":true,"allowUnsandboxedCommands":false}}"#;

pub(super) struct ClaudeCodeHeadless;

impl HeadlessCli for ClaudeCodeHeadless {
    fn provider_slug(&self) -> &'static str {
        "claude_code"
    }

    fn invocation(
        &self,
        _program: &Path,
        task: &AgentTask,
        files: &mut RunFiles,
    ) -> Result<HeadlessInvocation, PortError> {
        let mut args = args(&["-p", "--output-format", "stream-json", "--verbose"]);
        // `dontAsk` refuses whatever the user's own rules do not already allow.
        self::push_settings(&mut args, task, "dontAsk", files)?;
        Ok(HeadlessInvocation::with_stdin(args, task.prompt.clone()))
    }

    fn conversation(
        &self,
        task: &AgentTask,
        _folder: &Path,
        tools: ToolNames,
        files: &mut RunFiles,
    ) -> Result<Option<Conversation>, PortError> {
        let mut args = args(&["-p", "--output-format", "stream-json", "--verbose"]);
        args.extend(self::args(&["--input-format", "stream-json"]));
        args.extend(self::args(&["--permission-prompt-tool", "stdio"]));
        // `default` asks for whatever the user's own rules do not already allow.
        self::push_settings(&mut args, task, "default", files)?;
        let ceiling = task.settings.permission_ceiling();
        let dialogue = ClaudeCodeDialogue::new(tools, task.prompt.clone(), ceiling);
        Ok(Some((HeadlessInvocation::talking(args), Box::new(dialogue))))
    }

    fn reader(&self, tools: ToolNames) -> Box<dyn AgentOutputReader> {
        Box::new(ClaudeCodeReader::new(tools))
    }
}

/// What the task asks for. `careful` is the permission mode of a ceiling that grants no changes.
fn push_settings(
    args: &mut Vec<String>,
    task: &AgentTask,
    careful: &str,
    files: &RunFiles,
) -> Result<(), PortError> {
    let mut refused: Vec<String> = Vec::new();
    match task.settings.permission_ceiling() {
        // Read-only also overrides the rules of the user.
        PermissionCeiling::ReadOnly => {
            refused.extend(["Edit", "Write", "NotebookEdit", "Bash"].map(str::to_owned));
            args.extend(self::args(&["--permission-mode", careful]));
        }
        PermissionCeiling::WorkspaceWrite => args.extend(self::args(&[
            "--permission-mode",
            "acceptEdits",
            "--settings",
            SANDBOXED_COMMANDS,
        ])),
        PermissionCeiling::ApprovalRequired => {
            args.extend(self::args(&["--permission-mode", careful]));
        }
    }
    push_model(args, task);
    if !task.mcp_servers.is_empty() {
        let servers = mcp_entry::entries(&task.mcp_servers, |transport| {
            let mut entry = mcp_entry::common(transport);
            entry["type"] = match transport {
                McpTransport::Stdio { .. } => json!("stdio"),
                McpTransport::Http { .. } => json!("http"),
            };
            entry
        });
        let config = files.write_json("mcp.json", &json!({ "mcpServers": servers }))?;
        let mut allowed = Vec::new();
        for server in &task.mcp_servers {
            let name = |tool: &String| format!("mcp__{}__{}", server.id.as_str(), plain_name(tool));
            allowed.extend(server.allowed_tools.iter().map(name));
            refused.extend(server.refused_tools.iter().map(name));
        }
        args.extend([
            "--mcp-config".to_owned(),
            config.display().to_string(),
            "--allowedTools".to_owned(),
            allowed.join(","),
        ]);
    }
    if !refused.is_empty() {
        args.extend(["--disallowedTools".to_owned(), refused.join(",")]);
    }
    if let Some(effort) = task.settings.reasoning_effort() {
        args.extend(["--effort".to_owned(), effort.as_str().to_owned()]);
    }
    if let Some(instructions) = task.settings.system_instructions() {
        args.extend(["--append-system-prompt".to_owned(), instructions.to_owned()]);
    }
    Ok(())
}
