//! Claude Code: `claude -p`.

use std::path::Path;

use orch_application::shared::ports::PortError;
use orch_domain::{AgentTask, McpTransport, PermissionCeiling};
use serde_json::json;

use super::headless_invocation::{args, push_model};
use super::{HeadlessCli, HeadlessInvocation, RunFiles, mcp_entry};
use crate::board::agent_run_response::parse_claude_json_response;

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
        let mut args = args(&["-p", "--output-format", "json"]);
        // `dontAsk` refuses whatever the user's own rules do not already allow; read-only also
        // overrides those rules.
        args.extend(self::args(match task.settings.permission_ceiling() {
            PermissionCeiling::ReadOnly => &[
                "--permission-mode",
                "dontAsk",
                "--disallowedTools",
                "Edit,Write,NotebookEdit,Bash",
            ],
            PermissionCeiling::WorkspaceWrite => {
                &["--permission-mode", "acceptEdits", "--settings", SANDBOXED_COMMANDS]
            }
            PermissionCeiling::ApprovalRequired => &["--permission-mode", "dontAsk"],
        }));
        push_model(&mut args, task);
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
            let tools: Vec<_> = task
                .mcp_servers
                .iter()
                .map(|server| format!("mcp__{}", server.id.as_str()))
                .collect();
            args.extend([
                "--mcp-config".to_owned(),
                config.display().to_string(),
                "--allowedTools".to_owned(),
                tools.join(","),
            ]);
        }
        if let Some(effort) = task.settings.reasoning_effort() {
            args.extend(["--effort".to_owned(), effort.as_str().to_owned()]);
        }
        if let Some(instructions) = task.settings.system_instructions() {
            args.extend(["--append-system-prompt".to_owned(), instructions.to_owned()]);
        }
        Ok(HeadlessInvocation::with_stdin(args, task.prompt.clone()))
    }

    fn answer(&self, stdout: &str) -> String {
        parse_claude_json_response(stdout)
            .map_or_else(|| stdout.trim().to_owned(), |response| response.result_text)
    }
}
