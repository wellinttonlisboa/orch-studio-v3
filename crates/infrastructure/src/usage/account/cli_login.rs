//! [`CliLogin`].

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde_json::Value;
use tokio::process::Command;
use tracing::warn;

/// Names of the CLI in the keychain of macOS. It changed its own name, and kept these.
const SERVICE: &str = "cursor-access-token";
const ACCOUNT: &str = "cursor-user";
const PATIENCE: Duration = Duration::from_secs(20);

/// Where Grok Build keeps its login. It is read each time, and stays only in the memory.
#[derive(Debug, Clone)]
pub enum CliLogin {
    /// The keychain of macOS. The CLI writes there with the program of the system, so the same
    /// program reads it without asking the person.
    Keychain,
    /// The file of the other systems.
    File(PathBuf),
}

impl CliLogin {
    /// The place that the CLI uses in this system.
    #[must_use]
    pub fn of_this_computer() -> Self {
        if cfg!(target_os = "macos") {
            return Self::Keychain;
        }
        let name = if cfg!(windows) { "Cursor" } else { "cursor" };
        Self::File(dirs::config_dir().unwrap_or_default().join(name).join("auth.json"))
    }

    /// What opens the account. None when nobody signed in.
    pub(super) async fn token(&self) -> Option<String> {
        let token = match self {
            Self::Keychain => from_keychain().await,
            Self::File(path) => from_file(path).await,
        };
        token.filter(|own| !own.is_empty())
    }
}

async fn from_keychain() -> Option<String> {
    let mut program = Command::new("/usr/bin/security");
    program.args(["find-generic-password", "-a", ACCOUNT, "-s", SERVICE, "-w"]);
    program.stdin(Stdio::null()).stderr(Stdio::null()).kill_on_drop(true);
    let output = tokio::time::timeout(PATIENCE, program.output()).await.ok()?.ok()?;
    let written = output.status.success().then(|| String::from_utf8(output.stdout).ok())??;
    Some(written.trim().to_owned())
}

async fn from_file(path: &Path) -> Option<String> {
    let written = tokio::fs::read(path).await.ok()?;
    let file: Value = serde_json::from_slice(&written).ok()?;
    file["accessToken"].as_str().map(str::to_owned)
}

/// The CLI renews a login that is too old when it is asked who is there.
pub(super) async fn renew(program: &Path) {
    let mut asked = Command::new(program);
    asked.arg("status").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    asked.kill_on_drop(true);
    if !matches!(tokio::time::timeout(PATIENCE, asked.status()).await, Ok(Ok(_))) {
        warn!("Grok Build did not renew its login");
    }
}
