//! Codex: `codex app-server`.

use application::shared::ports::PortError;
use domain::{AgentTask, ConnectedMcpServer, McpTransport, PermissionCeiling, ReasoningEffort};
use serde_json::{Value, json};

use super::headless_invocation::args;
use super::skill_files::SkillFiles;
use super::{Conversation, HeadlessCli, HeadlessInvocation, RunFiles, Workplace, mcp_entry};
use crate::agent::dialogue::{CodexAppServerDialogue, CodexThread};

pub(super) struct CodexCliHeadless;

impl HeadlessCli for CodexCliHeadless {
    fn provider_slug(&self) -> &'static str {
        "codex_cli"
    }

    fn conversation(&self, task: &AgentTask, at: Workplace<'_>) -> Result<Conversation, PortError> {
        let mut args = args(&["app-server"]);
        push_effort(&mut args, task);
        let env = push_mcp_servers(&mut args, &task.mcp_servers);
        let mut invocation = HeadlessInvocation::talking(args);
        invocation.env = env;
        let thread = CodexThread {
            folder: at.folder.display().to_string(),
            prompt: task.prompt.clone(),
            images: task.images.iter().map(|own| own.path.clone()).collect(),
            model: task.settings.model().map(|model| model.as_str().to_owned()),
            instructions: instructions(task, at.files)?,
            ceiling: task.settings.permission_ceiling(),
            memory: task.memory.clone(),
        };
        Ok((invocation, Box::new(CodexAppServerDialogue::new(at.tools, thread))))
    }
}

/// With this ceiling Codex asks the person before any read, so the skills go whole.
fn instructions(task: &AgentTask, files: &RunFiles) -> Result<Option<String>, PortError> {
    if task.settings.permission_ceiling() == PermissionCeiling::ApprovalRequired {
        return task.settings.instructions().map_err(PortError::rejected);
    }
    Ok(SkillFiles::write(task, files)?.instructions)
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
