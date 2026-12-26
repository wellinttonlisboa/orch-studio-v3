//! OpenCode: `opencode run`.

use std::path::Path;

use orch_domain::{AgentTask, PermissionCeiling};

use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{HeadlessCli, HeadlessInvocation};

pub(super) struct OpenCodeHeadless;

impl HeadlessCli for OpenCodeHeadless {
    fn provider_slug(&self) -> &'static str {
        "opencode"
    }

    fn invocation(&self, _program: &Path, task: &AgentTask) -> HeadlessInvocation {
        let mut args = args(&[
            "run",
            "--agent",
            match task.settings.permission_ceiling() {
                PermissionCeiling::WorkspaceWrite => "build",
                PermissionCeiling::ReadOnly | PermissionCeiling::ApprovalRequired => "plan",
            },
        ]);
        push_model(&mut args, task);
        args.push(prompt_with_instructions(task));
        HeadlessInvocation::with_args(args)
    }
}
