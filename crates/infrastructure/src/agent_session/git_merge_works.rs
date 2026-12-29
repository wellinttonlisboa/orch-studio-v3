//! [`GitMergeWorks`].

use std::path::{Path, PathBuf};

use application::agent_session::ports::{MergeWorkChange, MergeWorks};
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{MergeWork, ProjectPath, SessionCopy};
use tokio::sync::Mutex;

use super::cli_session_copies::{folder_of, git_line};
use super::stored_merge_work::StoredMergeWork;
use crate::shared::safe_project_path::atomic_write;

const FILE: &str = "code-studio-merge.json";

/// Keeps the decisions beside what git knows about the copy. Git deletes them with it, and no
/// commit has them.
#[derive(Default)]
pub struct GitMergeWorks {
    /// An agent may answer while the person decides.
    changing: Mutex<()>,
}

async fn file_of(project: &ProjectPath, copy: &SessionCopy) -> Result<PathBuf, PortError> {
    let folder = folder_of(project, copy)?;
    let place = git_line(&folder, &["rev-parse", "--git-path", FILE]).await?;
    // Git tells it from the folder, or whole.
    Ok(folder.join(place))
}

async fn read(file: &Path) -> Result<MergeWork, PortError> {
    match tokio::fs::read(file).await {
        // What cannot be read was written by another version: the person decides again.
        Ok(bytes) => {
            Ok(serde_json::from_slice::<StoredMergeWork>(&bytes).map_or_default(Into::into))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(MergeWork::default()),
        Err(error) => Err(PortError::Io(format!("read {}: {error}", file.display()))),
    }
}

#[async_trait]
impl MergeWorks for GitMergeWorks {
    async fn load(
        &self,
        project: &ProjectPath,
        copy: &SessionCopy,
    ) -> Result<MergeWork, PortError> {
        read(&file_of(project, copy).await?).await
    }

    async fn change(
        &self,
        project: &ProjectPath,
        copy: &SessionCopy,
        change: MergeWorkChange,
    ) -> Result<MergeWork, PortError> {
        let file = file_of(project, copy).await?;
        let _alone = self.changing.lock().await;
        let mut work = read(&file).await?;
        change(&mut work);
        let bytes = serde_json::to_vec(&StoredMergeWork::from(&work));
        let bytes = bytes.map_err(|e| PortError::Io(format!("write what was decided: {e}")))?;
        atomic_write(&file, &bytes).await?;
        Ok(work)
    }
}
