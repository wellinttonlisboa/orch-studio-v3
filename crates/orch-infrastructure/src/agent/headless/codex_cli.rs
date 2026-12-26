//! Codex: `codex exec`.

use std::path::Path;

use orch_domain::{AgentTask, PermissionCeiling, ReasoningEffort};

use super::headless_invocation::{args, prompt_with_instructions, push_model};
use super::{HeadlessCli, HeadlessInvocation};

pub(super) struct CodexCliHeadless;

impl HeadlessCli for CodexCliHeadless {
    fn provider_slug(&self) -> &'static str {
        "codex_cli"
    }

    fn invocation(&self, _program: &Path, task: &AgentTask) -> HeadlessInvocation {
        let mut args = args(&[
            "exec",
            "--sandbox",
            match task.settings.permission_ceiling() {
                PermissionCeiling::WorkspaceWrite => "workspace-write",
                PermissionCeiling::ReadOnly | PermissionCeiling::ApprovalRequired => "read-only",
            },
        ]);
        push_model(&mut args, task);
        if let Some(effort) = task.settings.reasoning_effort() {
            let level = match effort {
                ReasoningEffort::Max => "xhigh",
                other => other.as_str(),
            };
            args.extend(["-c".to_owned(), format!("model_reasoning_effort=\"{level}\"")]);
        }
        args.push("-".to_owned());
        HeadlessInvocation::with_stdin(args, prompt_with_instructions(task))
    }
}
