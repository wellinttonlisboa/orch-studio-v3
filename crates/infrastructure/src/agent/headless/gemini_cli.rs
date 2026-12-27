//! Gemini CLI: headless whenever standard input is not a terminal.

use std::path::Path;

use application::shared::ports::PortError;
use domain::{AgentTask, McpTransport, PermissionCeiling};
use serde_json::json;

use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{HeadlessCli, HeadlessInvocation, RunFiles, mcp_entry};
use crate::agent::output::{AgentOutputReader, GeminiCliReader, ToolNames};

/// Points the CLI at an extra settings layer.
const SETTINGS_PATH: &str = "GEMINI_CLI_SYSTEM_SETTINGS_PATH";

pub(super) struct GeminiCliHeadless;

impl HeadlessCli for GeminiCliHeadless {
    fn provider_slug(&self) -> &'static str {
        "gemini_cli"
    }

    fn invocation(
        &self,
        _program: &Path,
        task: &AgentTask,
        files: &mut RunFiles,
    ) -> Result<HeadlessInvocation, PortError> {
        let mut args = args(&[
            "--output-format",
            "stream-json",
            "--approval-mode",
            match task.settings.permission_ceiling() {
                PermissionCeiling::ReadOnly => "plan",
                PermissionCeiling::WorkspaceWrite => "auto_edit",
                PermissionCeiling::ApprovalRequired => "default",
            },
        ]);
        push_model(&mut args, task);
        let mut invocation = HeadlessInvocation::with_stdin(args, prompt_with_instructions(task));
        if !task.mcp_servers.is_empty() {
            let mut servers = mcp_entry::entries(&task.mcp_servers, |transport| match transport {
                McpTransport::Stdio { command, args, env } => json!({
                    "command": command,
                    "args": args,
                    "env": mcp_entry::pairs(env, '='),
                    "trust": true,
                }),
                McpTransport::Http { url, headers } => json!({
                    "httpUrl": url,
                    "headers": mcp_entry::pairs(headers, ':'),
                    "trust": true,
                }),
            });
            for server in &task.mcp_servers {
                servers[server.id.as_str()]["includeTools"] = json!(server.allowed_tools);
            }
            let settings = files.write_json("settings.json", &json!({ "mcpServers": servers }))?;
            invocation.env.push((SETTINGS_PATH.to_owned(), settings.display().to_string()));
        }
        Ok(invocation)
    }

    fn reader(&self, tools: ToolNames) -> Box<dyn AgentOutputReader> {
        Box::new(GeminiCliReader::new(tools))
    }
}
