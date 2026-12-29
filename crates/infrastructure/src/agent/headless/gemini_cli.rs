//! Gemini CLI: `gemini --acp`, or one answer when it only reads.

use application::shared::ports::PortError;
use domain::{AgentMemory, AgentTask, McpTransport, PermissionCeiling};
use serde_json::json;

use super::headless_cli::monologue;
use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{Conversation, HeadlessCli, HeadlessInvocation, Workplace, mcp_entry};
use crate::agent::dialogue::{AcpDialogue, AcpSession, SeenImage};
use crate::agent::output::GeminiCliReader;

/// Points the CLI at an extra settings layer.
const SETTINGS_PATH: &str = "GEMINI_CLI_SYSTEM_SETTINGS_PATH";

pub(super) struct GeminiCliHeadless;

impl HeadlessCli for GeminiCliHeadless {
    fn provider_slug(&self) -> &'static str {
        "gemini_cli"
    }

    fn conversation(&self, task: &AgentTask, at: Workplace<'_>) -> Result<Conversation, PortError> {
        let Workplace { files, folder, tools, .. } = at;
        let ceiling = task.settings.permission_ceiling();
        // A run that only reads has nothing to ask. The other mode is the one that goes on with a
        // session, or begins another when it is gone.
        let reads = ceiling == PermissionCeiling::ReadOnly && task.memory == AgentMemory::None;
        let mut args = args(if reads { &["--output-format", "stream-json"] } else { &["--acp"] });
        args.extend(self::args(&[
            "--approval-mode",
            match ceiling {
                PermissionCeiling::ReadOnly => "plan",
                PermissionCeiling::WorkspaceWrite => "auto_edit",
                PermissionCeiling::ApprovalRequired => "default",
            },
        ]));
        push_model(&mut args, task);
        let prompt = prompt_with_instructions(task)?;
        let (mut invocation, dialogue): Conversation = if reads {
            let invocation = HeadlessInvocation::with_stdin(args, prompt);
            monologue(invocation, GeminiCliReader::new(tools))
        } else {
            let folder = folder.display().to_string();
            let images = SeenImage::of(task)?;
            let memory = task.memory.clone();
            let session = AcpSession { folder, prompt, images, ceiling, memory };
            (HeadlessInvocation::talking(args), Box::new(AcpDialogue::new(tools, session)))
        };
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
        Ok((invocation, dialogue))
    }
}
