//! [`person_git`].

use std::process::{Output, Stdio};
use std::time::Duration;

use application::shared::ports::PortError;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use tokio::time::timeout;

/// The checks that a repository runs before a commit or a push may take a while.
const LIMIT: Duration = Duration::from_mins(10);

/// Runs `git` as the person would, with their name, their credentials, and the checks of the
/// repository. `paths` goes in as a list that no name of a file can break.
pub(super) async fn person_git(
    folder: &str,
    args: &[&str],
    paths: &[&str],
) -> Result<Output, PortError> {
    let failed = |error: std::io::Error| PortError::Git(format!("git: {error}"));
    let mut command = Command::new("git");
    command.args(args);
    if !paths.is_empty() {
        command.args(["--pathspec-from-file=-", "--pathspec-file-nul"]);
    }
    let mut child = command
        .current_dir(folder)
        // Nobody is there to answer.
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_EDITOR", "true")
        .env("GIT_LITERAL_PATHSPECS", "1")
        // What it answers is read here.
        .env("LC_ALL", "C.UTF-8")
        .env("LANGUAGE", "C")
        .stdin(if paths.is_empty() { Stdio::null() } else { Stdio::piped() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(failed)?;
    let list = paths.join("\0");
    let input = child.stdin.take();
    let write = async move {
        if let Some(mut own) = input {
            // One that ended early tells why in what it wrote.
            let _ = own.write_all(list.as_bytes()).await;
        }
    };
    let run = async { tokio::join!(write, child.wait_with_output()).1 };
    let output = timeout(LIMIT, run).await;
    output.map_err(|_| PortError::Git("git took too long".to_owned()))?.map_err(failed)
}
