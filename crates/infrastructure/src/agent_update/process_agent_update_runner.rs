//! [`ProcessAgentUpdateRunner`].

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use application::agent_update::ports::AgentUpdateRunner;
use async_trait::async_trait;
use domain::{AgentUpdateCommand, AgentUpdateFailure};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;

use crate::agent::SearchPathResolver;
use crate::agent::search_path::is_valid_executable;

/// Some of them bring hundreds of megabytes.
const PATIENCE: Duration = Duration::from_mins(20);

/// Runs the installers of this computer, with the folders of programs that the person uses.
pub struct ProcessAgentUpdateRunner {
    search_path: Arc<SearchPathResolver>,
    patience: Duration,
}

impl ProcessAgentUpdateRunner {
    /// Looks for the programs with `search_path`.
    #[must_use]
    pub const fn new(search_path: Arc<SearchPathResolver>) -> Self {
        Self { search_path, patience: PATIENCE }
    }
}

#[async_trait]
impl AgentUpdateRunner for ProcessAgentUpdateRunner {
    async fn run(
        &self,
        command: &AgentUpdateCommand,
        tell: &(dyn Fn(String) + Send + Sync),
    ) -> Result<(), AgentUpdateFailure> {
        let not_started = || AgentUpdateFailure::NotStarted(command.program_name().to_owned());
        let folders = self.search_path.search_directories().await;
        let program = find(&command.program, &folders).ok_or_else(not_started)?;
        // Scripts of npm look for Node.js by themselves.
        let path = std::env::join_paths(folders.iter()).unwrap_or_else(|_| OsString::new());
        let mut process = Command::new(program);
        process.args(&command.args).env("PATH", path).env("NO_COLOR", "1");
        // Homebrew only looks for news once a day, and may ask before it goes on.
        process.env("HOMEBREW_AUTO_UPDATE_SECS", "1").env("HOMEBREW_NO_ASK", "1");
        process.env("HOMEBREW_NO_ENV_HINTS", "1").env("HOMEBREW_NO_COLOR", "1");
        process.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        process.kill_on_drop(true);
        if let Some(home) = dirs::home_dir() {
            process.current_dir(home);
        }
        let mut child = process.spawn().map_err(|_| not_started())?;
        let (Some(output), Some(errors)) = (child.stdout.take(), child.stderr.take()) else {
            return Err(not_started());
        };
        let work = async {
            tokio::join!(read(output, tell), read(errors, tell));
            child.wait().await
        };
        match tokio::time::timeout(self.patience, work).await {
            Ok(Ok(status)) if status.success() => Ok(()),
            Ok(Ok(status)) => Err(AgentUpdateFailure::Exited(status.code().unwrap_or(-1))),
            Ok(Err(_)) => Err(AgentUpdateFailure::Exited(-1)),
            Err(_) => Err(AgentUpdateFailure::TimedOut),
        }
    }
}

fn find(program: &str, folders: &[PathBuf]) -> Option<PathBuf> {
    let endings: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ""] } else { &[""] };
    let exists = |path: PathBuf| is_valid_executable(&path).then_some(path);
    if Path::new(program).is_absolute() {
        return exists(PathBuf::from(program));
    }
    let mut names = folders.iter().flat_map(|folder| {
        endings.iter().map(move |ending| folder.join(format!("{program}{ending}")))
    });
    names.find_map(exists)
}

async fn read(from: impl AsyncRead + Unpin, tell: &(dyn Fn(String) + Send + Sync)) {
    let mut lines = BufReader::new(from).split(b'\n');
    while let Ok(Some(line)) = lines.next_segment().await {
        let line = String::from_utf8_lossy(&line);
        // What moves a progress bar writes over the same line: the last is what stays.
        let shown = line.trim_end().rsplit('\r').next().unwrap_or_default();
        let shown = without_styles(shown);
        if !shown.trim().is_empty() {
            tell(shown);
        }
    }
}

/// Takes the colors of the terminal out.
fn without_styles(line: &str) -> String {
    let mut parts = line.split('\u{1b}');
    let mut shown = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let ends = part.strip_prefix('[').and_then(|own| own.find(|c: char| c.is_alphabetic()));
        shown.push_str(ends.map_or(part, |at| &part[at + 2..]));
    }
    shown
}

#[cfg(all(test, unix))]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use application::agent_update::ports::AgentUpdateRunner;
    use domain::{AgentUpdateCommand, AgentUpdateFailure};

    use super::ProcessAgentUpdateRunner;
    use crate::agent::SearchPathResolver;

    async fn run(program: &str, script: &str) -> (Result<(), AgentUpdateFailure>, Vec<String>) {
        let search_path = Arc::new(SearchPathResolver::new());
        let runner =
            ProcessAgentUpdateRunner { search_path, patience: Duration::from_millis(1_500) };
        let lines = Mutex::new(Vec::new());
        let tell = |line| lines.lock().expect("lines").push(line);
        let ended = runner.run(&AgentUpdateCommand::new(program, &["-c", script]), &tell).await;
        (ended, lines.into_inner().expect("lines"))
    }

    #[tokio::test]
    async fn what_it_writes_is_told_without_styles_and_progress() {
        let script = r"printf '\033[1;34m==>\033[0m Upgrading\n\n10%%\r100%%\n'";
        let (ended, lines) = run("sh", script).await;
        assert_eq!(ended, Ok(()));
        assert_eq!(lines, ["==> Upgrading", "100%"]);
    }

    #[tokio::test]
    async fn each_way_to_fail_is_told() {
        let (ended, lines) = run("/bin/sh", "echo no network >&2; exit 3").await;
        assert_eq!(
            (ended, lines.as_slice()),
            (Err(AgentUpdateFailure::Exited(3)), &["no network".to_owned()][..])
        );
        assert_eq!(run("sh", "sleep 9").await.0, Err(AgentUpdateFailure::TimedOut));
        let (ended, _) = run("no-such-installer", "").await;
        assert_eq!(ended, Err(AgentUpdateFailure::NotStarted("no-such-installer".to_owned())));
    }
}
