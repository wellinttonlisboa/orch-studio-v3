//! [`HeadlessInvocation`].

use std::path::Path;
use std::process::Stdio;

use orch_domain::AgentTask;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, Command};

/// Command line and standard input of one headless run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadlessInvocation {
    pub args: Vec<String>,
    /// Sent through standard input when the CLI reads it, which keeps the prompt out of the
    /// process list and free of argument size limits.
    pub stdin: Option<String>,
}

impl HeadlessInvocation {
    pub fn with_stdin(args: Vec<String>, stdin: String) -> Self {
        Self { args, stdin: Some(stdin) }
    }

    pub fn with_args(args: Vec<String>) -> Self {
        Self { args, stdin: None }
    }

    /// Command ready to spawn, with captured output.
    pub fn command(&self, program: &Path, working_directory: &str) -> Command {
        let mut command = Command::new(program);
        command
            .args(&self.args)
            .current_dir(working_directory)
            .kill_on_drop(true)
            .stdin(if self.stdin.is_some() { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    /// Writes the prompt in the background, so a CLI that answers early cannot block the caller.
    pub fn feed(self, child: &mut Child) {
        if let (Some(body), Some(mut stdin)) = (self.stdin, child.stdin.take()) {
            tokio::spawn(async move {
                let _ = stdin.write_all(body.as_bytes()).await;
                let _ = stdin.shutdown().await;
            });
        }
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
pub(super) fn prompt_with_instructions(task: &AgentTask) -> String {
    task.settings.system_instructions().map_or_else(
        || task.prompt.clone(),
        |instructions| {
            format!("<instructions>\n{instructions}\n</instructions>\n\n{}", task.prompt)
        },
    )
}
