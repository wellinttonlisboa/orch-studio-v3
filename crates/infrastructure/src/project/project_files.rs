//! [`ProjectFiles`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use application::project::ports::ProjectRepository;
use application::shared::ports::PortError;
use domain::{PROJECT_DIR, ProjectId};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::sync::Mutex;

use crate::shared::safe_project_path::{
    atomic_write, guard_persistence_file_path, resolve_safe_relative_path,
};

/// JSON files of `.code`, that go to the repository of a project and are the same for the team.
#[derive(Clone)]
pub struct ProjectFiles {
    projects: Arc<dyn ProjectRepository>,
    /// Held from the reading to the writing of a change.
    changing: Arc<Mutex<()>>,
}

impl ProjectFiles {
    /// Finds the folders of the registered projects.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects, changing: Arc::default() }
    }

    async fn path(&self, project_id: &ProjectId, name: &str) -> Result<PathBuf, PortError> {
        let project = self.projects.find_by_id(project_id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let name = format!("{PROJECT_DIR}/{name}");
        let path = resolve_safe_relative_path(Path::new(project.path().as_str()), &name)?;
        guard_persistence_file_path(&path, "project file")?;
        Ok(path)
    }

    /// What a file has, or the default when there is none.
    pub async fn read<T: DeserializeOwned + Default>(
        &self,
        project_id: &ProjectId,
        name: &str,
    ) -> Result<T, PortError> {
        read(&self.path(project_id, name).await?).await
    }

    /// Changes a file. A project that was not prepared has no place for it.
    pub async fn change<T: DeserializeOwned + Default + Serialize + Send, R>(
        &self,
        project_id: &ProjectId,
        name: &str,
        change: impl FnOnce(&mut T) -> Result<R, PortError> + Send,
    ) -> Result<R, PortError> {
        let path = self.path(project_id, name).await?;
        if !path.parent().is_some_and(Path::is_dir) {
            return Err(PortError::Refused {
                code: "project.not_prepared",
                subject: String::new(),
            });
        }
        let _changing = self.changing.lock().await;
        let mut content: T = read(&path).await?;
        let result = change(&mut content)?;
        let mut bytes = serde_json::to_vec_pretty(&content)
            .map_err(|e| PortError::Repository(format!("encode {name}: {e}")))?;
        bytes.push(b'\n');
        atomic_write(&path, &bytes).await?;
        Ok(result)
    }
}

async fn read<T: DeserializeOwned + Default>(path: &Path) -> Result<T, PortError> {
    match tokio::fs::read(path).await {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display()))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(PortError::Repository(format!("read {}: {e}", path.display()))),
    }
}
