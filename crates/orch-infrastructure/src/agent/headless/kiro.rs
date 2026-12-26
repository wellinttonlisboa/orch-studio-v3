//! Kiro: `kiro-cli chat --no-interactive`.

use std::path::Path;

use orch_domain::{AgentTask, PermissionCeiling};

use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{HeadlessCli, HeadlessInvocation};

pub(super) struct KiroHeadless;

impl HeadlessCli for KiroHeadless {
    fn provider_slug(&self) -> &'static str {
        "kiro"
    }

    fn invocation(&self, _program: &Path, task: &AgentTask) -> HeadlessInvocation {
        let mut args = args(&[
            "chat",
            "--no-interactive",
            match task.settings.permission_ceiling() {
                PermissionCeiling::WorkspaceWrite => "--trust-tools=read,grep,write",
                PermissionCeiling::ReadOnly | PermissionCeiling::ApprovalRequired => {
                    "--trust-tools=read,grep"
                }
            },
        ]);
        push_model(&mut args, task);
        if let Some(effort) = task.settings.reasoning_effort() {
            args.extend(["--effort".to_owned(), effort.as_str().to_owned()]);
        }
        HeadlessInvocation::with_stdin(args, prompt_with_instructions(task))
    }
}
