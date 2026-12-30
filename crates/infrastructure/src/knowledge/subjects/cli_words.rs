//! [`CliWordFinder`].

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use application::knowledge::ports::WordFinder;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{
    AgentExecutionSettings, AgentKindSlug, AgentMemory, AgentOutputChange, AgentOutputLog,
    AgentRequestAnswer, AgentTask, ModelId, OTHER_WORDS_BLOCK, ReasoningEffort,
    other_words_request,
};
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, BufReader};
use tracing::warn;

use crate::agent::{AgentCommand, AgentCommands, WorkEnd};
use crate::agent_run::RunVoice;
use crate::shared::safe_project_path::create_parent_dirs;

const REFUSED: &str = "knowledge.cli_refused";
const LIMIT: &str = "knowledge.cli_limit";
/// Nobody waits for it, but the next texts do.
const PATIENCE: Duration = Duration::from_mins(5);
/// More than this is not what was asked for.
const MOST_WORDS: usize = 600;

/// Asks the CLIs that are installed. They work in an empty folder and only read, so they see
/// nothing of the project but the texts.
pub struct CliWordFinder {
    commands: Arc<dyn AgentCommands>,
    folder: PathBuf,
}

impl CliWordFinder {
    /// Its empty folder goes in the configuration folder.
    #[must_use]
    pub fn new(commands: Arc<dyn AgentCommands>, config_dir: &Path) -> Self {
        Self { commands, folder: config_dir.join("runs").join("words") }
    }

    async fn ask(&self, task: &AgentTask) -> Result<AgentOutputLog, PortError> {
        let failed = |e: std::io::Error| PortError::Agent(format!("{}: {e}", task.provider_slug));
        create_parent_dirs(&self.folder.join("any"))?;
        let AgentCommand { program, invocation, dialogue } =
            self.commands.command_for(task, &self.folder).await?;
        let mut command = invocation.command(&program, &self.folder.to_string_lossy());
        // Leaving here stops the program.
        let mut child = command.stderr(Stdio::null()).spawn().map_err(failed)?;
        let _files = invocation.feed(&mut child);
        let (voice, spoken) = RunVoice::begin(dialogue);
        if let Some(input) = child.stdin.take() {
            spoken.go_to(input);
        }
        let mut log = AgentOutputLog::default();
        if let Some(output) = child.stdout.take() {
            let mut lines = BufReader::new(output).lines();
            while voice.over().is_none()
                && let Some(line) = lines.next_line().await.map_err(failed)?
            {
                for change in voice.hear(&line, &line) {
                    // It needs nothing for this.
                    if let AgentOutputChange::Asked { id, .. } = &change {
                        voice.answer(id, &AgentRequestAnswer::Deny);
                    }
                    log.apply(change, 0);
                }
            }
        }
        for change in voice.end() {
            log.apply(change, 0);
        }
        if log.limit.is_none() && voice.over().is_some_and(|(end, _)| end == WorkEnd::Failed) {
            warn!(cli = task.provider_slug, "the CLI told that it failed");
        }
        Ok(log)
    }
}

/// The smallest model that each CLI has for sure, because the plan of the person pays for it.
fn settings_for(cli: &str) -> AgentExecutionSettings {
    let (model, effort) = match cli {
        "claude_code" => (Some("haiku"), None),
        "gemini_cli" => (Some("flash-lite"), None),
        "codex_cli" => (None, Some(ReasoningEffort::Low)),
        _ => (None, None),
    };
    AgentExecutionSettings::small_question(model.and_then(|own| ModelId::new(own).ok()), effort)
}

#[derive(Deserialize)]
struct Item {
    id: usize,
    words: String,
}

/// The words for each of `count` texts. None when the answer has nothing of what was asked for.
fn told(answer: &str, count: usize) -> Option<Vec<String>> {
    let block = answer.split(&format!("```{OTHER_WORDS_BLOCK}")).nth(1)?.split("```").next()?;
    let items: Vec<Item> = serde_json::from_str(block.trim()).ok()?;
    let mut said: HashMap<usize, String> = items
        .into_iter()
        .map(|own| (own.id, own.words.chars().take(MOST_WORDS).collect()))
        .collect();
    let words: Vec<_> = (1..=count).map(|id| said.remove(&id).unwrap_or_default()).collect();
    words.iter().any(|own| !own.is_empty()).then_some(words)
}

#[async_trait]
impl WordFinder for CliWordFinder {
    async fn other_words(
        &self,
        cli: &AgentKindSlug,
        texts: Vec<String>,
    ) -> Result<Vec<String>, PortError> {
        let refused = |code| PortError::Refused { code, subject: cli.as_str().to_owned() };
        let task = AgentTask {
            provider_slug: cli.as_str().to_owned(),
            prompt: other_words_request(&texts),
            settings: settings_for(cli.as_str()),
            mcp_servers: Vec::new(),
            images: Vec::new(),
            memory: AgentMemory::None,
            additional_roots: Vec::new(),
        };
        let log = tokio::time::timeout(PATIENCE, self.ask(&task)).await;
        let log = match log {
            Ok(Ok(log)) => log,
            Ok(Err(error @ PortError::Refused { .. })) => return Err(error),
            Ok(Err(error)) => {
                warn!(%error, "the CLI did not work");
                return Err(refused(REFUSED));
            }
            Err(_) => return Err(refused(REFUSED)),
        };
        if log.limit.is_some() {
            return Err(refused(LIMIT));
        }
        told(&log.answer_text(), texts.len()).ok_or_else(|| refused(REFUSED))
    }
}

#[cfg(test)]
mod tests {
    use super::told;

    #[test]
    fn a_text_that_was_left_out_has_no_words() {
        let answer = "Here.\n```code-words\n[{\"id\":2,\"words\":\"refund, money\"},\
            {\"id\":9,\"words\":\"x\"}]\n```";
        assert_eq!(
            told(answer, 3),
            Some(vec![String::new(), "refund, money".into(), String::new()])
        );
        assert_eq!(told("I cannot do it.", 1), None);
        assert_eq!(told("```code-words\n[]\n```", 1), None);
    }
}
