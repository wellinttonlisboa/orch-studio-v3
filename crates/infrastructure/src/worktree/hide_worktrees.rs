//! [`hide_worktrees`].

use std::path::Path;

use application::shared::ports::PortError;

use super::cli_card_worktree_git::CliCardWorktreeGit;

/// Where the worktrees of the cards and of the conversations are, inside of a project.
pub const WORKTREES: &str = ".code/worktrees";

/// Keeps them out of what the person commits, only on this computer.
pub async fn hide_worktrees(project: &Path) -> Result<(), PortError> {
    let args = ["rev-parse", "--git-path", "info/exclude"];
    let exclude = project.join(CliCardWorktreeGit::run_git_public(project, &args).await?);
    let known = tokio::fs::read_to_string(&exclude).await.unwrap_or_default();
    let line = format!("{WORKTREES}/");
    if known.lines().any(|own| own.trim() == line) {
        return Ok(());
    }
    let failed = |e: std::io::Error| PortError::Io(format!("write {}: {e}", exclude.display()));
    if let Some(parent) = exclude.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(failed)?;
    }
    let end = if known.is_empty() || known.ends_with('\n') { "" } else { "\n" };
    tokio::fs::write(&exclude, format!("{known}{end}{line}\n")).await.map_err(failed)
}
