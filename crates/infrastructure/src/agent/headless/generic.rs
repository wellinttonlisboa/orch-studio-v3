//! Unnamed CLI: the prompt goes through standard input and nothing else is known about it.

use application::shared::ports::PortError;
use domain::AgentTask;

use super::headless_cli::monologue;
use super::headless_invocation::prompt_with_instructions;
use super::{Conversation, HeadlessCli, HeadlessInvocation, Workplace};
use crate::agent::output::PlainTextReader;

pub(super) struct GenericHeadless;

impl HeadlessCli for GenericHeadless {
    fn provider_slug(&self) -> &'static str {
        "generic"
    }

    fn conversation(&self, task: &AgentTask, _: Workplace<'_>) -> Result<Conversation, PortError> {
        Ok(monologue(
            HeadlessInvocation::with_stdin(Vec::new(), prompt_with_instructions(task)?),
            PlainTextReader::default(),
        ))
    }
}
