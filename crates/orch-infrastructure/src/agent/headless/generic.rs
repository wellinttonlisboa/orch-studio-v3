//! Unnamed CLI: the prompt goes through standard input and nothing else is known about it.

use std::path::Path;

use orch_application::shared::ports::PortError;
use orch_domain::AgentTask;

use super::headless_invocation::prompt_with_instructions;
use super::{HeadlessCli, HeadlessInvocation, RunFiles};

pub(super) struct GenericHeadless;

impl HeadlessCli for GenericHeadless {
    fn provider_slug(&self) -> &'static str {
        "generic"
    }

    fn invocation(
        &self,
        _program: &Path,
        task: &AgentTask,
        _files: &mut RunFiles,
    ) -> Result<HeadlessInvocation, PortError> {
        Ok(HeadlessInvocation::with_stdin(Vec::new(), prompt_with_instructions(task)))
    }
}
