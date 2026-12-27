//! OpenCode: `opencode run`.

use std::path::Path;

use application::shared::ports::PortError;
use domain::{AgentTask, McpTransport, PermissionCeiling};
use serde_json::{Map, json};

use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{HeadlessCli, HeadlessInvocation, RunFiles, mcp_entry};
use crate::agent::output::{AgentOutputReader, OpenCodeReader, ToolNames};

/// Configuration layered over the user's own.
const INLINE_CONFIG: &str = "OPENCODE_CONFIG_CONTENT";

pub(super) struct OpenCodeHeadless;

impl HeadlessCli for OpenCodeHeadless {
    fn provider_slug(&self) -> &'static str {
        "opencode"
    }

    fn invocation(
        &self,
        _program: &Path,
        task: &AgentTask,
        _files: &mut RunFiles,
    ) -> Result<HeadlessInvocation, PortError> {
        let mut args = args(&[
            "run",
            "--format",
            "json",
            "--agent",
            match task.settings.permission_ceiling() {
                PermissionCeiling::WorkspaceWrite => "build",
                PermissionCeiling::ReadOnly | PermissionCeiling::ApprovalRequired => "plan",
            },
        ]);
        push_model(&mut args, task);
        args.push(prompt_with_instructions(task));
        let mut invocation = HeadlessInvocation::with_args(args);
        if !task.mcp_servers.is_empty() {
            let servers = mcp_entry::entries(&task.mcp_servers, |transport| match transport {
                McpTransport::Stdio { command, args, env } => {
                    let line: Vec<_> = std::iter::once(command).chain(args).collect();
                    json!({
                        "type": "local",
                        "command": line,
                        "environment": mcp_entry::pairs(env, '='),
                        "enabled": true,
                    })
                }
                McpTransport::Http { url, headers } => json!({
                    "type": "remote",
                    "url": url,
                    "headers": mcp_entry::pairs(headers, ':'),
                    "enabled": true,
                }),
            });
            // The last rule that matches wins: everything off first, then what is allowed.
            let mut rules = Map::new();
            for server in &task.mcp_servers {
                rules.insert(format!("{}_*", server.id.as_str()), json!("deny"));
            }
            for server in &task.mcp_servers {
                for tool in &server.allowed_tools {
                    let name = format!("{}_{}", server.id.as_str(), mcp_entry::plain_name(tool));
                    rules.insert(name, json!("allow"));
                }
            }
            let config = json!({ "mcp": servers, "permission": rules }).to_string();
            invocation.env.push((INLINE_CONFIG.to_owned(), config));
        }
        Ok(invocation)
    }

    fn reader(&self, tools: ToolNames) -> Box<dyn AgentOutputReader> {
        Box::new(OpenCodeReader::new(tools))
    }
}
