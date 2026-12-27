//! [`LinkedTerminalCommand`].

use std::io;
use std::path::{Path, PathBuf};

use application::shared::ports::PortError;
use application::system::ports::{TerminalCommand, TerminalView};
use async_trait::async_trait;
use domain::CommandName;

use super::shell_path::{ShellPath, shell, shell_name};
use crate::agent::search_path::is_valid_executable;

/// Keeps a link to this program in `~/.local/bin`, which needs no password. The link itself tells
/// what is installed and by which name.
pub struct LinkedTerminalCommand {
    home: PathBuf,
    program: PathBuf,
    path: ShellPath,
}

impl LinkedTerminalCommand {
    /// In the terminal of the person.
    pub fn of_the_person() -> Result<Self, PortError> {
        let home = dirs::home_dir().ok_or_else(|| failure("no home folder"))?;
        Self::of_this_program(home, ShellPath::OfThePerson)
    }

    /// With `home` in place of the folder of the person, and a terminal that only looks there.
    pub fn inside(home: &Path) -> Result<Self, PortError> {
        let path = ShellPath::Fixed(vec![home.join(".local").join("bin")]);
        Self::of_this_program(home.to_owned(), path)
    }

    /// For the program that is running.
    fn of_this_program(home: PathBuf, path: ShellPath) -> Result<Self, PortError> {
        let program = std::env::current_exe().and_then(std::fs::canonicalize).map_err(failure)?;
        Ok(Self { home, program, path })
    }

    fn folder(&self) -> PathBuf {
        self.home.join(".local").join("bin")
    }

    /// A link to this program, or one that this program left behind when it moved.
    fn is_ours(&self, path: &Path) -> bool {
        let Ok(target) = std::fs::read_link(path) else { return false };
        std::fs::canonicalize(path).map_or_else(
            |_| target.file_name() == self.program.file_name(),
            |target| target == self.program,
        )
    }

    /// Our links and their names.
    fn links(&self) -> Vec<(PathBuf, CommandName)> {
        let entries = std::fs::read_dir(self.folder()).into_iter().flatten().flatten();
        let ours = entries.map(|entry| entry.path()).filter(|path| self.is_ours(path));
        let mut links: Vec<_> = ours
            .filter_map(|path| {
                let name = CommandName::new(path.file_name()?.to_str()?).ok()?;
                Some((path, name))
            })
            .collect();
        links.sort();
        links
    }

    fn shown(&self, path: &Path) -> String {
        path.strip_prefix(&self.home).map_or_else(
            |_| path.display().to_string(),
            |inside| Path::new("~").join(inside).display().to_string(),
        )
    }
}

fn failure(error: impl std::fmt::Display) -> PortError {
    PortError::Io(error.to_string())
}

#[async_trait]
impl TerminalCommand for LinkedTerminalCommand {
    fn supported(&self) -> bool {
        cfg!(unix)
    }

    async fn installed(&self) -> Option<CommandName> {
        // One that leads nowhere does not work.
        let working = |(path, _): &(PathBuf, CommandName)| path.exists();
        self.links().into_iter().find(working).map(|(_, name)| name)
    }

    fn place(&self, name: &CommandName) -> String {
        self.shown(&self.folder().join(name.as_str()))
    }

    fn path_line(&self) -> String {
        let file = match shell_name(&shell()) {
            "fish" => return "fish_add_path ~/.local/bin".to_owned(),
            "zsh" => "~/.zshrc",
            "bash" if cfg!(target_os = "macos") => "~/.bash_profile",
            "bash" => "~/.bashrc",
            _ => "~/.profile",
        };
        format!("echo 'export PATH=\"$HOME/.local/bin:$PATH\"' >> {file}")
    }

    async fn look(&self, name: &CommandName) -> TerminalView {
        let folder = self.folder();
        let folders = self.path.folders().await;
        let folder_on_path = folders.contains(&folder);
        // Whatever is already in our folder has the name too, even off the PATH.
        let first =
            folders.iter().chain([&folder]).map(|folder| folder.join(name.as_str())).find(|path| {
                is_valid_executable(path) || (path.starts_with(&folder) && path.is_symlink())
            });
        let other = first.filter(|path| !self.is_ours(path));
        TerminalView { other_program: other.map(|path| self.shown(&path)), folder_on_path }
    }

    async fn install(&self, name: &CommandName) -> Result<(), PortError> {
        let folder = self.folder();
        std::fs::create_dir_all(&folder).map_err(failure)?;
        let place = folder.join(name.as_str());
        if self.is_ours(&place) {
            std::fs::remove_file(&place).map_err(failure)?;
        }
        // Fails when something is there, so nothing is ever replaced.
        link(&self.program, &place).map_err(|error| match error.kind() {
            io::ErrorKind::AlreadyExists => {
                PortError::Refused { code: "command.name_taken", subject: self.shown(&place) }
            }
            _ => failure(error),
        })?;
        for (path, _) in self.links().into_iter().filter(|(path, _)| *path != place) {
            std::fs::remove_file(path).map_err(failure)?;
        }
        Ok(())
    }

    async fn remove(&self) -> Result<(), PortError> {
        for (path, _) in self.links() {
            std::fs::remove_file(path).map_err(failure)?;
        }
        Ok(())
    }
}

#[cfg(unix)]
fn link(program: &Path, place: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(program, place)
}

#[cfg(not(unix))]
fn link(_program: &Path, _place: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(all(test, unix))]
mod tests {
    use std::path::Path;

    use tempfile::TempDir;

    use super::{CommandName, LinkedTerminalCommand, ShellPath, TerminalCommand, link};

    fn name(text: &str) -> CommandName {
        CommandName::new(text).expect("name")
    }

    fn command(home: &Path, folders: &[&str]) -> LinkedTerminalCommand {
        let program = home.join("app/cs");
        std::fs::create_dir_all(home.join("app")).expect("app");
        std::fs::write(&program, "").expect("program");
        LinkedTerminalCommand {
            home: home.to_owned(),
            program: std::fs::canonicalize(program).expect("path"),
            path: ShellPath::Fixed(folders.iter().map(|folder| home.join(folder)).collect()),
        }
    }

    #[tokio::test]
    async fn it_has_one_name_at_a_time_and_goes_away_whole() {
        let home = TempDir::new().expect("home");
        let cs = command(home.path(), &[".local/bin"]);
        assert_eq!(cs.installed().await, None);
        cs.install(&name("cs")).await.expect("install");
        cs.install(&name("cs")).await.expect("again");
        assert_eq!(cs.installed().await, Some(name("cs")));
        let view = cs.look(&name("cs")).await;
        assert!(view.folder_on_path && view.other_program.is_none());

        cs.install(&name("code-studio")).await.expect("other name");
        assert_eq!(cs.installed().await, Some(name("code-studio")));
        assert!(!home.path().join(".local/bin/cs").is_symlink());
        cs.remove().await.expect("remove");
        assert_eq!(cs.installed().await, None);
    }

    #[tokio::test]
    async fn another_program_is_never_replaced() {
        let home = TempDir::new().expect("home");
        let cs = command(home.path(), &["brew", ".local/bin"]);
        std::fs::create_dir_all(home.path().join("brew")).expect("folder");
        std::fs::write(home.path().join("brew/cs"), "theirs").expect("theirs");
        assert_eq!(cs.look(&name("cs")).await.other_program.as_deref(), Some("~/brew/cs"));

        let own = home.path().join(".local/bin");
        std::fs::create_dir_all(&own).expect("folder");
        std::fs::write(own.join("tool"), "theirs").expect("theirs");
        let error = cs.install(&name("tool")).await.expect_err("taken");
        assert_eq!(error.message(), ("command.name_taken", "~/.local/bin/tool"));
        assert_eq!(std::fs::read_to_string(own.join("tool")).expect("read"), "theirs");
        cs.remove().await.expect("remove");
        assert!(own.join("tool").exists());
    }

    #[tokio::test]
    async fn a_link_left_behind_by_a_program_that_moved_is_renewed() {
        let home = TempDir::new().expect("home");
        let cs = command(home.path(), &[]);
        let own = home.path().join(".local/bin");
        std::fs::create_dir_all(&own).expect("folder");
        link(Path::new("/gone/cs"), &own.join("cs")).expect("old link");
        assert_eq!(cs.installed().await, None);
        let view = cs.look(&name("cs")).await;
        assert!(view.other_program.is_none() && !view.folder_on_path);
        cs.install(&name("cs")).await.expect("install");
        assert_eq!(cs.installed().await, Some(name("cs")));
    }
}
