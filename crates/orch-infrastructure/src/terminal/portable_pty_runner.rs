//! `portable-pty` [`PtyRunner`] adapter.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

use orch_application::shared::ports::PortError;
use orch_application::terminal::ports::{PtyRunner, SpawnPtyRequest};
use orch_domain::{TerminalSession, TerminalSessionId};
use portable_pty::{CommandBuilder, PtySize, native_pty_system};

struct SessionHandle {
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    master: Arc<Mutex<Box<dyn portable_pty::MasterPty + Send>>>,
    _child: Box<dyn portable_pty::Child + Send + Sync>,
    output: tokio::sync::broadcast::Sender<Vec<u8>>,
}

/// Host PTY sessions keyed by domain session id.
pub struct PortablePtyRunner {
    sessions: tokio::sync::Mutex<HashMap<String, SessionHandle>>,
}

impl PortablePtyRunner {
    /// Creates an empty session registry.
    #[must_use]
    pub fn new() -> Self {
        Self { sessions: tokio::sync::Mutex::new(HashMap::new()) }
    }

    /// Subscribes to streamed stdout/stderr bytes for a session.
    pub async fn subscribe_output(
        &self,
        id: &TerminalSessionId,
    ) -> Option<tokio::sync::broadcast::Receiver<Vec<u8>>> {
        let sessions = self.sessions.lock().await;
        sessions.get(id.as_str()).map(|s| s.output.subscribe())
    }

    /// Subscribes using a raw session id string from the transport layer.
    pub async fn subscribe_output_id(
        &self,
        id: &str,
    ) -> Option<tokio::sync::broadcast::Receiver<Vec<u8>>> {
        let sessions = self.sessions.lock().await;
        sessions.get(id).map(|s| s.output.subscribe())
    }
}

impl Default for PortablePtyRunner {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl PtyRunner for PortablePtyRunner {
    async fn spawn(&self, request: SpawnPtyRequest) -> Result<TerminalSession, PortError> {
        let program = if request.program.is_empty() {
            std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned())
        } else {
            request.program
        };

        let cwd = request.working_directory.as_str().to_owned();
        let agent_slug = request.agent_slug.clone();
        let args = request.args;

        let (tx, _rx) = tokio::sync::broadcast::channel(256);
        let tx_reader = tx.clone();

        let handle = tokio::task::spawn_blocking(move || {
            spawn_pty_session(&program, &args, &cwd, tx_reader)
        })
        .await
        .map_err(|e| PortError::Terminal(format!("join spawn: {e}")))??;

        {
            let mut sessions = self.sessions.lock().await;
            sessions.insert(request.session_id.as_str().to_owned(), handle);
        }

        TerminalSession::running(request.session_id, agent_slug)
            .map_err(|e| PortError::Terminal(e.to_string()))
    }

    async fn write_input(
        &self,
        session_id: &TerminalSessionId,
        data: &[u8],
    ) -> Result<(), PortError> {
        let writer = {
            let sessions = self.sessions.lock().await;
            let session = sessions
                .get(session_id.as_str())
                .ok_or_else(|| PortError::Terminal("session not found".to_owned()))?;
            let writer = Arc::clone(&session.writer);
            drop(sessions);
            writer
        };
        let payload = data.to_vec();
        tokio::task::spawn_blocking(move || -> Result<(), PortError> {
            let mut guard = writer
                .lock()
                .map_err(|_| PortError::Terminal("writer lock poisoned".to_owned()))?;
            guard.write_all(&payload).map_err(|e| PortError::Terminal(format!("write: {e}")))
        })
        .await
        .map_err(|e| PortError::Terminal(format!("join write: {e}")))?
    }

    async fn resize(
        &self,
        session_id: &TerminalSessionId,
        rows: u16,
        cols: u16,
    ) -> Result<(), PortError> {
        let master = {
            let sessions = self.sessions.lock().await;
            let session = sessions
                .get(session_id.as_str())
                .ok_or_else(|| PortError::Terminal("session not found".to_owned()))?;
            let master = Arc::clone(&session.master);
            drop(sessions);
            master
        };
        tokio::task::spawn_blocking(move || -> Result<(), PortError> {
            let guard = master
                .lock()
                .map_err(|_| PortError::Terminal("master lock poisoned".to_owned()))?;
            guard
                .resize(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 })
                .map_err(|e| PortError::Terminal(format!("resize: {e}")))
        })
        .await
        .map_err(|e| PortError::Terminal(format!("join resize: {e}")))?
    }

    async fn stop(&self, session_id: &TerminalSessionId) -> Result<(), PortError> {
        self.sessions.lock().await.remove(session_id.as_str());
        Ok(())
    }
}

fn spawn_pty_session(
    program: &str,
    args: &[String],
    cwd: &str,
    output_tx: tokio::sync::broadcast::Sender<Vec<u8>>,
) -> Result<SessionHandle, PortError> {
    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize { rows: 24, cols: 80, pixel_width: 0, pixel_height: 0 })
        .map_err(|e| PortError::Terminal(format!("openpty: {e}")))?;

    let mut cmd = CommandBuilder::new(program);
    cmd.cwd(cwd);
    for arg in args {
        cmd.arg(arg);
    }

    let child =
        pair.slave.spawn_command(cmd).map_err(|e| PortError::Terminal(format!("spawn: {e}")))?;
    drop(pair.slave);

    let mut reader =
        pair.master.try_clone_reader().map_err(|e| PortError::Terminal(format!("reader: {e}")))?;
    let writer =
        pair.master.take_writer().map_err(|e| PortError::Terminal(format!("writer: {e}")))?;

    let output_feed = output_tx.clone();
    std::thread::spawn(move || {
        let mut buf = [0_u8; 8_192];
        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(count) => {
                    if output_feed.send(buf[..count].to_vec()).is_err() {
                        break;
                    }
                }
            }
        }
    });

    let writer: Arc<Mutex<Box<dyn Write + Send>>> = Arc::new(Mutex::new(writer));
    let master: Arc<Mutex<Box<dyn portable_pty::MasterPty + Send>>> =
        Arc::new(Mutex::new(pair.master));

    Ok(SessionHandle { writer, master, _child: child, output: output_tx })
}
