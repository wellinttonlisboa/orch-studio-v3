//! Cursor: `cursor-agent -p`, or `cursor agent -p` for the app binary.

use std::path::Path;

use orch_domain::{AgentTask, PermissionCeiling};

use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{HeadlessCli, HeadlessInvocation};
use crate::board::agent_run_response::parse_claude_json_response;

pub(super) struct CursorCliHeadless;

impl HeadlessCli for CursorCliHeadless {
    fn provider_slug(&self) -> &'static str {
        "cursor_cli"
    }

    fn invocation(&self, program: &Path, task: &AgentTask) -> HeadlessInvocation {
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
        args.push(prompt_with_instructions(task));
        HeadlessInvocation::with_args(args)
    }

    fn answer(&self, stdout: &str) -> String {
        parse_claude_json_response(stdout)
            .map_or_else(|| stdout.trim().to_owned(), |response| response.result_text)
    }
}
