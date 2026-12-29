//! Kiro: `kiro-cli chat --no-interactive`.

use std::path::PathBuf;

use application::shared::ports::PortError;
use domain::{AgentTask, PermissionCeiling};
use serde_json::json;

use super::headless_cli::monologue;
use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{Conversation, HeadlessCli, HeadlessInvocation, Workplace, mcp_entry};
use crate::agent::output::PlainTextReader;

pub(super) struct KiroHeadless;

impl HeadlessCli for KiroHeadless {
    fn provider_slug(&self) -> &'static str {
        "kiro"
    }

    fn conversation(&self, task: &AgentTask, at: Workplace<'_>) -> Result<Conversation, PortError> {
        let Workplace { files, .. } = at;
        let mut trusted = match task.settings.permission_ceiling() {
            PermissionCeiling::WorkspaceWrite => vec!["read", "grep", "write"],
            PermissionCeiling::ReadOnly | PermissionCeiling::ApprovalRequired => {
                vec!["read", "grep"]
            }
        }
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
        let mut args = args(&["chat", "--no-interactive"]);
        // MCP servers of one launch can only come from an agent file in Kiro's own folder.
        if let (false, Some(home)) = (task.mcp_servers.is_empty(), kiro_home()) {
            let mut servers = mcp_entry::entries(&task.mcp_servers, mcp_entry::common);
            for server in &task.mcp_servers {
                servers[server.id.as_str()]["disabledTools"] = json!(server.refused_tools);
            }
            let agent = json!({
                "tools": ["*"],
                "mcpServers": servers,
                "includeMcpJson": true,
            });
            let name = files.write_json_in(&home.join("agents"), &agent)?;
            args.extend(["--agent".to_owned(), name]);
            for server in &task.mcp_servers {
                let name = |tool: &String| format!("@{}/{tool}", server.id.as_str());
                trusted.extend(server.allowed_tools.iter().map(name));
            }
        }
        args.push(format!("--trust-tools={}", trusted.join(",")));
        push_model(&mut args, task);
        if let Some(effort) = task.settings.reasoning_effort() {
            args.extend(["--effort".to_owned(), effort.as_str().to_owned()]);
        }
        Ok(monologue(
            HeadlessInvocation::with_stdin(args, prompt_with_instructions(task)?),
            PlainTextReader::default(),
        ))
    }
}

fn kiro_home() -> Option<PathBuf> {
    std::env::var_os("KIRO_HOME")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".kiro")))
}
