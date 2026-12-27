//! Cursor: `cursor-agent -p`, or `cursor agent -p` for the app binary.

use std::path::Path;

use application::shared::ports::PortError;
use domain::{AgentTask, PermissionCeiling};
use serde_json::json;

use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{HeadlessCli, HeadlessInvocation, RunFiles, mcp_entry};
use crate::board::agent_run_response::parse_claude_json_response;

pub(super) struct CursorCliHeadless;

impl HeadlessCli for CursorCliHeadless {
    fn provider_slug(&self) -> &'static str {
        "cursor_cli"
    }

    fn invocation(
        &self,
        program: &Path,
        task: &AgentTask,
        files: &mut RunFiles,
    ) -> Result<HeadlessInvocation, PortError> {
        let is_app = program
            .file_stem()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("cursor"));
        let mut args = if is_app { args(&["agent"]) } else { Vec::new() };
        args.extend(self::args(&["-p", "--output-format", "json"]));
        // Print mode rejects what needs approval; `--force` lifts that, so it only comes with the
        // sandbox on.
        args.extend(self::args(match task.settings.permission_ceiling() {
            PermissionCeiling::ReadOnly => &["--mode", "ask"],
            PermissionCeiling::WorkspaceWrite => &["--force", "--sandbox", "enabled"],
            PermissionCeiling::ApprovalRequired => &[],
        }));
        push_model(&mut args, task);
        // The CLI cannot refuse single tools in one launch, so a server with a refused tool stays
        // out: offering it whole would ignore what the person chose.
        let whole: Vec<_> = task
            .mcp_servers
            .iter()
            .filter(|server| server.refused_tools.is_empty())
            .cloned()
            .collect();
        // Nor does it have an option for MCP servers of one launch, but a plugin folder may carry
        // them.
        if !whole.is_empty() {
            let servers = mcp_entry::entries(&whole, mcp_entry::common);
            files
                .write_json(".cursor-plugin/plugin.json", &json!({ "name": "code-studio-run" }))?;
            files.write_json("mcp.json", &json!({ "mcpServers": servers }))?;
            args.extend([
                "--plugin-dir".to_owned(),
                files.path().display().to_string(),
                "--approve-mcps".to_owned(),
            ]);
        }
        args.push(prompt_with_instructions(task));
        Ok(HeadlessInvocation::with_args(args))
    }

    fn answer(&self, stdout: &str) -> String {
        parse_claude_json_response(stdout)
            .map_or_else(|| stdout.trim().to_owned(), |response| response.result_text)
    }
}
