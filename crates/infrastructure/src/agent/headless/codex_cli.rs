//! Codex: `codex exec`, or `codex app-server` when a person may answer.

use std::path::Path;

use application::shared::ports::PortError;
use domain::{AgentTask, ConnectedMcpServer, McpTransport, PermissionCeiling, ReasoningEffort};
use serde_json::{Value, json};

use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{Conversation, HeadlessCli, HeadlessInvocation, RunFiles, mcp_entry};
use crate::agent::dialogue::{CodexAppServerDialogue, CodexThread};
use crate::agent::output::{AgentOutputReader, CodexCliReader, ToolNames};

pub(super) struct CodexCliHeadless;

impl HeadlessCli for CodexCliHeadless {
    fn provider_slug(&self) -> &'static str {
        "codex_cli"
    }

    fn invocation(
        &self,
        _program: &Path,
        task: &AgentTask,
        _files: &mut RunFiles,
    ) -> Result<HeadlessInvocation, PortError> {
        let mut args = args(&[
            "exec",
            "--json",
            "--sandbox",
            match task.settings.permission_ceiling() {
                PermissionCeiling::WorkspaceWrite => "workspace-write",
                PermissionCeiling::ReadOnly | PermissionCeiling::ApprovalRequired => "read-only",
            },
        ]);
        push_model(&mut args, task);
        push_effort(&mut args, task);
        let env = push_mcp_servers(&mut args, &task.mcp_servers);
        args.push("-".to_owned());
        let mut invocation = HeadlessInvocation::with_stdin(args, prompt_with_instructions(task));
        invocation.env = env;
        Ok(invocation)
    }

    fn conversation(
        &self,
        task: &AgentTask,
        folder: &Path,
        tools: ToolNames,
        _files: &mut RunFiles,
    ) -> Result<Option<Conversation>, PortError> {
        let mut args = args(&["app-server"]);
        push_effort(&mut args, task);
        let env = push_mcp_servers(&mut args, &task.mcp_servers);
        let mut invocation = HeadlessInvocation::talking(args);
        invocation.env = env;
        let thread = CodexThread {
            folder: folder.display().to_string(),
            prompt: task.prompt.clone(),
            model: task.settings.model().map(|model| model.as_str().to_owned()),
            instructions: task.settings.system_instructions().map(str::to_owned),
            ceiling: task.settings.permission_ceiling(),
        };
        Ok(Some((invocation, Box::new(CodexAppServerDialogue::new(tools, thread)))))
    }

    fn reader(&self, tools: ToolNames) -> Box<dyn AgentOutputReader> {
        Box::new(CodexCliReader::new(tools))
    }
}

fn push_effort(args: &mut Vec<String>, task: &AgentTask) {
    if let Some(effort) = task.settings.reasoning_effort() {
        let level = match effort {
            ReasoningEffort::Max => "xhigh",
            other => other.as_str(),
        };
        args.extend(["-c".to_owned(), format!("model_reasoning_effort=\"{level}\"")]);
    }
}

/// Declares the servers through `-c` overrides, which hold only variable names; the values travel
/// in the returned environment.
fn push_mcp_servers(
    args: &mut Vec<String>,
    servers: &[ConnectedMcpServer],
) -> Vec<(String, String)> {
    let mut env = Vec::new();
    for server in servers {
        let mut set = |key: &str, value: String| {
            args.extend([
                "-c".to_owned(),
                format!("mcp_servers.{}.{key}={value}", server.id.as_str()),
            ]);
        };
        set("enabled_tools", toml(&json!(server.allowed_tools)));
        set("default_tools_approval_mode", toml(&json!("approve")));
        match &server.transport {
            McpTransport::Stdio { command, args, env: variables } => {
                set("command", toml(&json!(command)));
                set("args", toml(&json!(args)));
                let names: Vec<_> =
                    mcp_entry::split(variables, '=').map(|(name, _)| name).collect();
                set("env_vars", toml(&json!(names)));
                env.extend(
                    mcp_entry::split(variables, '=')
                        .map(|(name, value)| (name.to_owned(), value.to_owned())),
                );
            }
            McpTransport::Http { url, headers } => {
                set("url", toml(&json!(url)));
                let mut fields = Vec::new();
                for (header, value) in mcp_entry::split(headers, ':') {
                    let name = format!("CODE_STUDIO_MCP_HEADER_{}", env.len());
                    fields.push(format!("{}={}", toml(&json!(header)), toml(&json!(name))));
                    env.push((name, value.to_owned()));
                }
                set("env_http_headers", format!("{{{}}}", fields.join(",")));
            }
        }
    }
    env
}

/// JSON strings and lists of strings are valid TOML values.
fn toml(value: &Value) -> String {
    value.to_string()
}
