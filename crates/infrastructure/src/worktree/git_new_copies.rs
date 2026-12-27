//! [`GitNewCopies`].

use std::path::{Path, PathBuf};

use application::project_action::ports::NewCopies;
use application::shared::ports::PortError;
use async_trait::async_trait;

use super::cli_card_worktree_git::CliCardWorktreeGit;

/// It is in the folder that git has for each worktree, so it goes away with it, and nobody finds
/// it among the files.
const MARK: &str = "code-studio-new";

async fn mark_of(folder: &Path) -> Option<PathBuf> {
    let args = ["rev-parse", "--absolute-git-dir"];
    let own = CliCardWorktreeGit::run_git_public(folder, &args).await.ok()?;
    Some(Path::new(&own).join(MARK))
}

/// Remembers that nothing was prepared in a worktree yet.
pub async fn mark_new_copy(folder: &Path) -> Result<(), PortError> {
    let Some(mark) = mark_of(folder).await else { return Ok(()) };
    let made = tokio::fs::write(&mark, b"").await;
    made.map_err(|e| PortError::Io(format!("write {}: {e}", mark.display())))
}

/// Worktrees of git that were marked when they were made.
#[derive(Debug, Default, Clone, Copy)]
pub struct GitNewCopies;

#[async_trait]
impl NewCopies for GitNewCopies {
    async fn is_new(&self, folder: &str) -> bool {
        mark_of(Path::new(folder)).await.is_some_and(|mark| mark.is_file())
    }

    async fn prepared(&self, folder: &str) {
        if let Some(mark) = mark_of(Path::new(folder)).await {
            // When it stays, the next agent only prepares the copy again.
            let _ = tokio::fs::remove_file(mark).await;
        }
    }
}
