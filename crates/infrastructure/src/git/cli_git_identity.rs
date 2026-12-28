//! [`CliGitIdentity`].

use std::process::Stdio;

use application::git::ports::GitIdentity;
use async_trait::async_trait;
use tokio::process::Command;

/// Asks the `git` CLI.
#[derive(Debug, Default, Clone, Copy)]
pub struct CliGitIdentity;

#[async_trait]
impl GitIdentity for CliGitIdentity {
    async fn name(&self) -> Option<String> {
        let mut git = Command::new("git");
        git.args(["config", "--global", "user.name"]).stdin(Stdio::null()).stderr(Stdio::null());
        let told = git.kill_on_drop(true).output().await.ok()?;
        let name = String::from_utf8(told.stdout).ok()?.trim().to_owned();
        (told.status.success() && !name.is_empty()).then_some(name)
    }
}
