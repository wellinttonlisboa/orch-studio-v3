//! [`PtyTerminals`].

use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use application::shared::ports::PortError;
use application::terminal::ports::{TerminalFeed, Terminals};
use async_trait::async_trait;
use domain::{
    OpenTerminal, TerminalAction, TerminalPlace, TerminalSession, TerminalSessionId, TerminalState,
};
use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};

use super::program_label::program_label;
use super::written_output::WrittenOutput;

/// Size until the screen says its own.
const FIRST_SIZE: PtySize = PtySize { rows: 24, cols: 80, pixel_width: 0, pixel_height: 0 };

struct Terminal {
    session: TerminalSession,
    shell_pid: Option<u32>,
    writer: Mutex<Box<dyn Write + Send>>,
    master: Mutex<Box<dyn MasterPty + Send>>,
    killer: Mutex<Box<dyn ChildKiller + Send + Sync>>,
    output: Arc<Mutex<WrittenOutput>>,
    /// The code of the shell, once it ended.
    ended: Arc<Mutex<Option<u32>>>,
}

/// Terminals as pseudo-terminals of the system, with the shell of the person.
#[derive(Default)]
pub struct PtyTerminals {
    /// Oldest first.
    open: Mutex<Vec<Arc<Terminal>>>,
    opened: AtomicU64,
}

/// What a panic left behind is still good to read here: each value is written whole.
fn locked<T: ?Sized>(own: &Mutex<T>) -> MutexGuard<'_, T> {
    own.lock().unwrap_or_else(PoisonError::into_inner)
}

fn failed(what: &str, error: &impl std::fmt::Display) -> PortError {
    PortError::Terminal(format!("{what}: {error}"))
}

/// Runs what may block away from the async threads.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, PortError> + Send + 'static,
) -> Result<T, PortError> {
    tokio::task::spawn_blocking(work).await.map_err(|e| failed("join", &e))?
}

impl PtyTerminals {
    /// None is open.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn find(&self, id: &TerminalSessionId) -> Result<Arc<Terminal>, PortError> {
        let found = locked(&self.open).iter().find(|own| &own.session.id == id).cloned();
        found.ok_or_else(|| PortError::missing("terminal.not_found", ""))
    }
}

#[async_trait]
impl Terminals for PtyTerminals {
    async fn open(
        &self,
        place: TerminalPlace,
        folder: Option<&str>,
        action: Option<TerminalAction>,
    ) -> Result<TerminalSession, PortError> {
        let home = || dirs::home_dir().unwrap_or_default().to_string_lossy().into_owned();
        let folder = folder.map_or_else(home, ToOwned::to_owned);
        if !Path::new(&folder).is_dir() {
            return Err(PortError::invalid("project.not_a_folder", folder));
        }
        let number = self.opened.fetch_add(1, Ordering::Relaxed) + 1;
        let id =
            TerminalSessionId::new(format!("terminal-{number}")).map_err(PortError::rejected)?;
        let terminal = blocking(move || start(id, place, folder, action)).await?;
        let session = terminal.session.clone();
        locked(&self.open).push(Arc::new(terminal));
        Ok(session)
    }

    async fn list(&self) -> Result<Vec<OpenTerminal>, PortError> {
        let open = locked(&self.open).clone();
        let mut listed = Vec::with_capacity(open.len());
        for terminal in open {
            let ended = *locked(&terminal.ended);
            let state = match (ended, foreground(&terminal)) {
                (Some(code), _) => TerminalState::Ended(Some(code)),
                (None, Some(pid)) => command_line(pid)
                    .await
                    .map_or(TerminalState::Idle, |own| TerminalState::Running(program_label(&own))),
                (None, None) => TerminalState::Idle,
            };
            listed.push(OpenTerminal { session: terminal.session.clone(), state });
        }
        Ok(listed)
    }

    async fn write(&self, id: &TerminalSessionId, data: &[u8]) -> Result<(), PortError> {
        let (terminal, data) = (self.find(id)?, data.to_vec());
        blocking(move || {
            let mut writer = locked(&terminal.writer);
            writer.write_all(&data).and_then(|()| writer.flush()).map_err(|e| failed("write", &e))
        })
        .await
    }

    async fn resize(&self, id: &TerminalSessionId, rows: u16, cols: u16) -> Result<(), PortError> {
        let size = PtySize { rows: rows.max(1), cols: cols.max(1), ..FIRST_SIZE };
        let terminal = self.find(id)?;
        blocking(move || locked(&terminal.master).resize(size).map_err(|e| failed("resize", &e)))
            .await
    }

    async fn close(&self, id: &TerminalSessionId) -> Result<(), PortError> {
        let Ok(terminal) = self.find(id) else { return Ok(()) };
        locked(&self.open).retain(|own| &own.session.id != id);
        blocking(move || {
            if locked(&terminal.ended).is_none() {
                // It may have ended in between.
                let _ = locked(&terminal.killer).kill();
            }
            Ok(())
        })
        .await
    }

    async fn follow(&self, id: &TerminalSessionId) -> Result<TerminalFeed, PortError> {
        let terminal = self.find(id)?;
        Ok(locked(&terminal.output).follow())
    }
}

fn start(
    id: TerminalSessionId,
    place: TerminalPlace,
    folder: String,
    action: Option<TerminalAction>,
) -> Result<Terminal, PortError> {
    let pair = native_pty_system().openpty(FIRST_SIZE).map_err(|e| failed("openpty", &e))?;
    // The login shell of the person: an app opened by the system does not have their PATH.
    let mut command = CommandBuilder::new_default_prog();
    command.cwd(&folder);
    command.env("TERM", "xterm-256color");
    command.env("COLORTERM", "truecolor");
    let shell = program_label(&command.get_shell());
    let mut child = pair.slave.spawn_command(command).map_err(|e| failed("spawn", &e))?;
    drop(pair.slave);

    let mut reader = pair.master.try_clone_reader().map_err(|e| failed("reader", &e))?;
    let writer = pair.master.take_writer().map_err(|e| failed("writer", &e))?;
    let output = Arc::new(Mutex::new(WrittenOutput::new()));
    let written = Arc::clone(&output);
    std::thread::spawn(move || {
        let mut piece = [0_u8; 8_192];
        while let Ok(count @ 1..) = reader.read(&mut piece) {
            locked(&written).add(&piece[..count]);
        }
    });

    let ended = Arc::new(Mutex::new(None));
    let (shell_pid, killer) = (child.process_id(), child.clone_killer());
    let (code, told) = (Arc::clone(&ended), Arc::clone(&output));
    std::thread::spawn(move || {
        let status = child.wait();
        *locked(&code) = Some(status.map_or(1, |own| own.exit_code()));
        locked(&told).end();
    });

    Ok(Terminal {
        session: TerminalSession { id, place, folder, shell, action },
        shell_pid,
        writer: Mutex::new(writer),
        master: Mutex::new(pair.master),
        killer: Mutex::new(killer),
        output,
        ended,
    })
}

/// The program that has the terminal now, when it is not the shell.
#[cfg(unix)]
fn foreground(terminal: &Terminal) -> Option<u32> {
    let leader = locked(&terminal.master).process_group_leader()?;
    let leader = u32::try_from(leader).ok()?;
    (Some(leader) != terminal.shell_pid).then_some(leader)
}

/// Windows does not tell it.
#[cfg(not(unix))]
fn foreground(_: &Terminal) -> Option<u32> {
    None
}

/// How a program was started.
async fn command_line(pid: u32) -> Option<String> {
    let mut ps = tokio::process::Command::new("ps");
    let output = ps.args(["-o", "args=", "-p", &pid.to_string()]).output().await.ok()?;
    let line = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!line.is_empty()).then_some(line)
}

#[cfg(all(test, unix))]
#[path = "pty_terminals_test.rs"]
mod tests;
