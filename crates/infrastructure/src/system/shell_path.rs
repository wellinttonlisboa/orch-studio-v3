//! [`ShellPath`].

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use tracing::debug;

/// The files of a shell may take a while.
const LIMIT: Duration = Duration::from_secs(8);
const BEGIN: &str = "__cs_path_begin__";
const END: &str = "__cs_path_end__";

/// Folders where a new terminal of the person looks for programs.
pub enum ShellPath {
    /// Asks the shell of the person each time, since its files may have just changed.
    OfThePerson,
    /// Always these.
    Fixed(Vec<PathBuf>),
}

impl ShellPath {
    /// The folders, in order. Empty when the shell does not answer.
    pub async fn folders(&self) -> Vec<PathBuf> {
        match self {
            Self::Fixed(folders) => folders.clone(),
            Self::OfThePerson => {
                let asked = tokio::task::spawn_blocking(|| ask(&shell())).await;
                asked.ok().flatten().unwrap_or_default()
            }
        }
    }
}

/// Shell of the person.
pub(super) fn shell() -> String {
    std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned())
}

/// Name of a shell, without its folder.
pub(super) fn shell_name(shell: &str) -> &str {
    Path::new(shell).file_name().and_then(|name| name.to_str()).unwrap_or("sh")
}

/// Starts the shell as a terminal does, so that it reads the same files. It gets a terminal of its
/// own: an interactive shell would otherwise take the one that Code Studio may be running in.
fn ask(shell: &str) -> Option<Vec<PathBuf>> {
    let pair = native_pty_system().openpty(PtySize::default()).ok()?;
    let mut command = CommandBuilder::new(shell);
    let list = if shell_name(shell) == "fish" { "$(string join : $PATH)" } else { "$PATH" };
    // Two pieces, so that a shell that repeats the command does not look like the answer.
    let (begin, end) = (BEGIN.split_at(6), END.split_at(6));
    let print = format!(
        "printf '%s%s%s%s%s' '{}' '{}' \"{list}\" '{}' '{}'",
        begin.0, begin.1, end.0, end.1
    );
    command.args(["-l", "-i", "-c", &print]);
    let mut child = pair.slave.spawn_command(command).ok()?;
    drop(pair.slave);
    let mut reader = pair.master.try_clone_reader().ok()?;
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut said = Vec::new();
        let mut piece = [0; 4096];
        while let Ok(count @ 1..) = reader.read(&mut piece) {
            said.extend_from_slice(&piece[..count]);
            if let Some(folders) = answer(&String::from_utf8_lossy(&said)) {
                let _ = send.send(folders);
                return;
            }
        }
    });
    let folders = receive.recv_timeout(LIMIT).ok();
    if folders.is_none() {
        debug!(shell, "the shell did not tell its PATH");
    }
    let _ = child.kill();
    let _ = child.wait();
    folders
}

fn answer(said: &str) -> Option<Vec<PathBuf>> {
    let (_, rest) = said.split_once(BEGIN)?;
    let (list, _) = rest.split_once(END)?;
    Some(std::env::split_paths(list).filter(|folder| !folder.as_os_str().is_empty()).collect())
}

#[cfg(all(test, unix))]
mod tests {
    use std::path::PathBuf;

    use super::{answer, ask};

    #[test]
    fn a_shell_answers_among_whatever_its_files_print() {
        let said = "Welcome!\r\n__cs_path_begin__/a:/b c__cs_path_end__% ";
        assert_eq!(answer(said), Some(vec![PathBuf::from("/a"), PathBuf::from("/b c")]));
        assert_eq!(answer("__cs_path_begin__/a"), None);
    }

    #[test]
    fn the_shell_of_this_computer_tells_its_folders() {
        let folders = ask("/bin/sh").expect("folders");
        assert!(folders.contains(&PathBuf::from("/usr/bin")), "{folders:?}");
    }
}
