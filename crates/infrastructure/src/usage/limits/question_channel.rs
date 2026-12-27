//! [`QuestionChannel`].

use std::path::Path;
use std::process::Stdio;

use application::shared::ports::PortError;
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

fn failed(error: &impl std::fmt::Display) -> PortError {
    PortError::Io(format!("limits of a CLI: {error}"))
}

/// A CLI that answers questions, a JSON object in each line. It ends with this value.
pub(super) struct QuestionChannel {
    _child: Child,
    questions: ChildStdin,
    answers: Lines<BufReader<ChildStdout>>,
}

impl QuestionChannel {
    /// Starts the CLI outside of any project, so that nothing of one is read.
    pub(super) fn open(program: &Path, args: &[&str]) -> Result<Self, PortError> {
        let mut child = Command::new(program)
            .args(args)
            .current_dir(std::env::temp_dir())
            .kill_on_drop(true)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| failed(&e))?;
        let (Some(questions), Some(answers)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(failed(&"no pipes"));
        };
        Ok(Self { _child: child, questions, answers: BufReader::new(answers).lines() })
    }

    pub(super) async fn tell(&mut self, message: &Value) -> Result<(), PortError> {
        self.questions
            .write_all(format!("{message}\n").as_bytes())
            .await
            .map_err(|e| failed(&e))?;
        self.questions.flush().await.map_err(|e| failed(&e))
    }

    /// Asks, and takes the first line in which `answer` finds something.
    pub(super) async fn ask(
        &mut self,
        question: &Value,
        answer: impl Fn(&mut Value) -> Option<Value>,
    ) -> Result<Value, PortError> {
        self.tell(question).await?;
        while let Some(line) = self.answers.next_line().await.map_err(|e| failed(&e))? {
            let Ok(mut message) = serde_json::from_str::<Value>(&line) else { continue };
            if let Some(answer) = answer(&mut message) {
                return Ok(answer);
            }
        }
        Err(failed(&"it ended without an answer"))
    }
}
