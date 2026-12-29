//! OpenCode: `opencode acp`, or `opencode run` when it only reads.

use application::shared::ports::PortError;
use domain::{AgentMemory, AgentTask, McpTransport, PermissionCeiling};
use serde_json::{Map, json};

use super::headless_cli::monologue;
use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{Conversation, HeadlessCli, HeadlessInvocation, Workplace, mcp_entry};
use crate::agent::dialogue::{AcpDialogue, AcpSession, SeenImage};
use crate::agent::output::OpenCodeReader;

/// Configuration layered over the user's own.
const INLINE_CONFIG: &str = "OPENCODE_CONFIG_CONTENT";

pub(super) struct OpenCodeHeadless;

impl HeadlessCli for OpenCodeHeadless {
    fn provider_slug(&self) -> &'static str {
        "opencode"
    }

    fn conversation(&self, task: &AgentTask, at: Workplace<'_>) -> Result<Conversation, PortError> {
        let Workplace { folder, tools, .. } = at;
        let ceiling = task.settings.permission_ceiling();
        let prompt = prompt_with_instructions(task)?;
        // The last rule that matches wins. A command has no sandbox here, so even an agent that
        // may change the project asks before it runs one.
        let mut rules = Map::new();
        let mut config = Map::new();
        let reads = ceiling == PermissionCeiling::ReadOnly;
        // The agent that only plans may still run commands.
        rules.insert("bash".to_owned(), json!(if reads { "deny" } else { "ask" }));
        let alone = task.memory == AgentMemory::None;
        let (mut invocation, dialogue): Conversation = if reads && alone {
            let mut args = args(&["run", "--format", "json", "--agent", "plan"]);
            push_model(&mut args, task);
            args.push(prompt);
            monologue(HeadlessInvocation::with_args(args), OpenCodeReader::new(tools))
        } else {
            if ceiling == PermissionCeiling::ApprovalRequired {
                rules.insert("edit".to_owned(), json!("ask"));
                rules.insert("webfetch".to_owned(), json!("ask"));
            }
            config.insert("default_agent".to_owned(), json!(if reads { "plan" } else { "build" }));
            // Otherwise a refusal ends the work instead of only the action.
            config.insert("experimental".to_owned(), json!({ "continue_loop_on_deny": true }));
            if let Some(model) = task.settings.model() {
                config.insert("model".to_owned(), json!(model.as_str()));
            }
            let folder = folder.display().to_string();
            let images = SeenImage::of(task)?;
            let memory = task.memory.clone();
            let session = AcpSession { folder, prompt, images, ceiling, memory };
            let dialogue = AcpDialogue::new(tools, session);
            (HeadlessInvocation::talking(self::args(&["acp"])), Box::new(dialogue))
        };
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
            // Everything off first, then what is allowed.
            for server in &task.mcp_servers {
                rules.insert(format!("{}_*", server.id.as_str()), json!("deny"));
            }
            for server in &task.mcp_servers {
                for tool in &server.allowed_tools {
                    let name = format!("{}_{}", server.id.as_str(), mcp_entry::plain_name(tool));
                    rules.insert(name, json!("allow"));
                }
            }
            config.insert("mcp".to_owned(), json!(servers));
        }
        config.insert("permission".to_owned(), json!(rules));
        invocation.env.push((INLINE_CONFIG.to_owned(), json!(config).to_string()));
        Ok((invocation, dialogue))
    }
}
