//! Local programs: one JSON message per line.

use std::io::ErrorKind;
use std::path::PathBuf;
use std::process::Stdio;

use async_trait::async_trait;
use orch_domain::McpProbeFailure;
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

use super::probe_error::ProbeError;
use super::rpc_channel::RpcChannel;
use super::rpc_reply::reply_to;

pub struct StdioChannel {
    /// Killed when the channel goes away.
    _child: Child,
    stdin: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
}

impl StdioChannel {
    /// Starts the program. `folders` is the full search path: an app opened from the desktop gets
    /// a short one.
    pub fn open(
        command: &str,
        args: &[String],
        env: &[String],
        folders: &[PathBuf],
    ) -> Result<Self, ProbeError> {
        let mut program = Command::new(located(command, folders));
        program
            .args(args)
            .envs(std::env::join_paths(folders).ok().map(|path| ("PATH", path)))
            .envs(env.iter().filter_map(|entry| entry.split_once('=')))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        let mut child = program.spawn().map_err(|error| match error.kind() {
            ErrorKind::NotFound => ProbeError::new(McpProbeFailure::CommandNotFound, command),
            _ => ProbeError::new(McpProbeFailure::Unreachable, error),
        })?;
        match (child.stdin.take(), child.stdout.take()) {
            (Some(stdin), Some(stdout)) => {
                Ok(Self { _child: child, stdin, lines: BufReader::new(stdout).lines() })
            }
            _ => Err(ProbeError::new(McpProbeFailure::Unreachable, command)),
        }
    }
}

/// Windows starts only `.exe` files by their bare name, and `npx` is a script there.
fn located(command: &str, folders: &[PathBuf]) -> PathBuf {
    let bare = cfg!(windows) && !command.contains(['/', '\\', '.']);
    folders
        .iter()
        .filter(|_| bare)
        .flat_map(|folder| {
            ["exe", "cmd", "bat"].map(|kind| folder.join(command).with_extension(kind))
        })
        .find(|file| file.is_file())
        .unwrap_or_else(|| PathBuf::from(command))
}

#[async_trait]
impl RpcChannel for StdioChannel {
    async fn call(&mut self, request: &Value, id: i64) -> Result<Value, ProbeError> {
        self.notify(request).await?;
        // Programs also print notices and their own requests; only the reply matters.
        while let Some(line) = self
            .lines
            .next_line()
            .await
            .map_err(|error| ProbeError::new(McpProbeFailure::InvalidReply, error))?
        {
            let message = serde_json::from_str(&line).unwrap_or_default();
            if let Some(reply) = reply_to(id, &message) {
                return reply;
            }
        }
        Err(ProbeError::new(McpProbeFailure::Unreachable, ""))
    }

    async fn notify(&mut self, message: &Value) -> Result<(), ProbeError> {
        let line = format!("{message}\n");
        self.stdin
            .write_all(line.as_bytes())
            .await
            .map_err(|error| ProbeError::new(McpProbeFailure::Unreachable, error))
    }
}
