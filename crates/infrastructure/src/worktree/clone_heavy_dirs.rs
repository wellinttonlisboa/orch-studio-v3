//! Copy-on-write clone of heavy untracked folders.

use std::path::Path;
use std::process::Stdio;

use application::shared::ports::PortError;
use application::worktree::ports::CardWorktreeClone;
use async_trait::async_trait;
use domain::COPY_ON_WRITE_DIRS;
use tokio::process::Command;

/// Clones `node_modules` and `target` with the copy-on-write of the filesystem when it can.
#[derive(Debug, Default, Clone, Copy)]
pub struct CloneHeavyDirs;

async fn clone_one(source: &Path, dest: &Path) -> Result<(), PortError> {
    if !source.is_dir() || dest.exists() {
        return Ok(());
    }
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| PortError::Io(format!("mkdir {}: {e}", parent.display())))?;
    }
    let mut command = Command::new("cp");
    if cfg!(target_os = "macos") {
        command.args(["-cR"]);
    } else {
        command.args(["-a", "--reflink=auto"]);
    }
    let status = command
        .arg(source)
        .arg(dest)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .status()
        .await
        .map_err(|e| PortError::Io(format!("clone {}: {e}", source.display())))?;
    if status.success() {
        Ok(())
    } else {
        Err(PortError::Io(format!("clone {}", source.display())))
    }
}

#[async_trait]
impl CardWorktreeClone for CloneHeavyDirs {
    async fn clone_heavy_dirs(&self, source: &str, worktree: &str) -> Result<(), PortError> {
        let source = Path::new(source);
        let worktree = Path::new(worktree);
        for name in COPY_ON_WRITE_DIRS {
            clone_one(&source.join(name), &worktree.join(name)).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use application::worktree::ports::CardWorktreeClone;

    use super::CloneHeavyDirs;

    #[tokio::test]
    async fn copies_node_modules_when_the_worktree_does_not_have_it() {
        let source = tempfile::tempdir().expect("source");
        let worktree = tempfile::tempdir().expect("worktree");
        let modules = source.path().join("node_modules");
        std::fs::create_dir(&modules).expect("mkdir");
        std::fs::write(modules.join("pkg.js"), "ok").expect("write");
        CloneHeavyDirs
            .clone_heavy_dirs(
                source.path().to_string_lossy().as_ref(),
                worktree.path().to_string_lossy().as_ref(),
            )
            .await
            .expect("clone");
        assert_eq!(
            std::fs::read_to_string(worktree.path().join("node_modules/pkg.js")).expect("read"),
            "ok"
        );
    }
}
