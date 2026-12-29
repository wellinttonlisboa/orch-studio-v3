//! [`HeadlessInvocation`].

use std::path::Path;
use std::process::Stdio;

use application::shared::ports::PortError;
use domain::AgentTask;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, Command};

use super::RunFiles;

/// Command line and standard input of one headless run.
#[derive(Debug)]
pub struct HeadlessInvocation {
    pub args: Vec<String>,
    /// Sent through standard input when the CLI reads it, which keeps the prompt out of the
    /// process list and free of argument size limits.
    pub stdin: Option<String>,
    /// Added to the environment of the CLI.
    pub env: Vec<(String, String)>,
    /// Whether standard input stays open for a conversation.
    talks: bool,
    files: Option<RunFiles>,
}

impl HeadlessInvocation {
    pub fn with_stdin(args: Vec<String>, stdin: String) -> Self {
        Self { args, stdin: Some(stdin), env: Vec::new(), talks: false, files: None }
    }

    pub fn with_args(args: Vec<String>) -> Self {
        Self { args, stdin: None, env: Vec::new(), talks: false, files: None }
    }

    /// Leaves standard input to a dialogue.
    pub fn talking(args: Vec<String>) -> Self {
        Self { talks: true, ..Self::with_args(args) }
    }

    /// Command ready to spawn, with captured output.
    pub fn command(&self, program: &Path, working_directory: &str) -> Command {
        let mut command = Command::new(program);
        command
            .args(&self.args)
            .envs(self.env.iter().map(|(key, value)| (key, value)))
            .current_dir(working_directory)
            .kill_on_drop(true)
            .stdin(if self.stdin.is_some() || self.talks { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    /// Keeps the configuration files of the run with it.
    #[must_use]
    pub fn owning(mut self, files: RunFiles) -> Self {
        self.files = Some(files);
        self
    }

    /// Writes the prompt in the background, so a CLI that answers early cannot block the caller.
    /// The returned files must live as long as the process.
    #[must_use = "dropping the files removes the configuration the CLI is reading"]
    pub fn feed(self, child: &mut Child) -> Option<RunFiles> {
        if let Some(body) = self.stdin
            && let Some(mut stdin) = child.stdin.take()
        {
            tokio::spawn(async move {
                let _ = stdin.write_all(body.as_bytes()).await;
                let _ = stdin.shutdown().await;
            });
        }
        self.files
    }
}

/// Argument list from literals.
pub(super) fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

/// Appends `--model` when the task names one.
pub(super) fn push_model(args: &mut Vec<String>, task: &AgentTask) {
    if let Some(model) = task.settings.model() {
        args.extend(["--model".to_owned(), model.as_str().to_owned()]);
    }
}

/// Prompt with the profile instructions on top, for CLIs without a flag for them.
pub(super) fn prompt_with_instructions(task: &AgentTask) -> Result<String, PortError> {
    Ok(task.settings.instructions().map_err(PortError::rejected)?.map_or_else(
        || task.prompt.clone(),
        |instructions| {
            format!("<instructions>\n{instructions}\n</instructions>\n\n{}", task.prompt)
        },
    ))
}
