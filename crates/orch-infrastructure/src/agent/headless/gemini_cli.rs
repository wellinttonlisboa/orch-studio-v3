//! Gemini CLI: headless whenever standard input is not a terminal.

use std::path::Path;

use orch_domain::{AgentTask, PermissionCeiling};

use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{HeadlessCli, HeadlessInvocation};

pub(super) struct GeminiCliHeadless;

impl HeadlessCli for GeminiCliHeadless {
    fn provider_slug(&self) -> &'static str {
        "gemini_cli"
    }

    fn invocation(&self, _program: &Path, task: &AgentTask) -> HeadlessInvocation {
        let mut args = args(&[
            "--approval-mode",
            match task.settings.permission_ceiling() {
                PermissionCeiling::ReadOnly => "plan",
                PermissionCeiling::WorkspaceWrite => "auto_edit",
                PermissionCeiling::ApprovalRequired => "default",
            },
        ]);
        push_model(&mut args, task);
        HeadlessInvocation::with_stdin(args, prompt_with_instructions(task))
    }
}
