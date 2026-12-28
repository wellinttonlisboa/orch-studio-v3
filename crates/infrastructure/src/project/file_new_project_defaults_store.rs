//! [`FileNewProjectDefaultsStore`].

use std::path::{Path, PathBuf};

use application::project::ports::NewProjectDefaultsStore;
use application::shared::ports::PortError;
use domain::NewProjectDefaults;
use serde::{Deserialize, Serialize};

use crate::shared::safe_project_path::{atomic_write, guard_persistence_file_path};

const FILE: &str = "new-projects.json";

/// Keeps what is done with new projects in a file of the person.
pub struct FileNewProjectDefaultsStore {
    path: PathBuf,
}

/// What is missing was never chosen.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Stored {
    prepare_after_clone: Option<bool>,
    create_repository: Option<bool>,
}

impl FileNewProjectDefaultsStore {
    /// Keeps the file in the configuration folder.
    #[must_use]
    pub fn new(config_dir: &Path) -> Self {
        Self { path: config_dir.join(FILE) }
    }
}

#[async_trait::async_trait]
impl NewProjectDefaultsStore for FileNewProjectDefaultsStore {
    async fn load(&self) -> Result<NewProjectDefaults, PortError> {
        guard_persistence_file_path(&self.path, "new projects")?;
        let stored: Stored = match tokio::fs::read(&self.path).await {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|error| PortError::Repository(format!("{FILE}: {error}")))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Stored::default(),
            Err(error) => return Err(PortError::Io(format!("read {FILE}: {error}"))),
        };
        let usual = NewProjectDefaults::default();
        Ok(NewProjectDefaults {
            prepare_after_clone: stored.prepare_after_clone.unwrap_or(usual.prepare_after_clone),
            create_repository: stored.create_repository.unwrap_or(usual.create_repository),
        })
    }

    async fn save(&self, defaults: NewProjectDefaults) -> Result<(), PortError> {
        let stored = Stored {
            prepare_after_clone: Some(defaults.prepare_after_clone),
            create_repository: Some(defaults.create_repository),
        };
        let bytes = serde_json::to_vec_pretty(&stored)
            .map_err(|error| PortError::Repository(format!("{FILE}: {error}")))?;
        atomic_write(&self.path, &bytes).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn without_a_choice_everything_is_done() {
        let dir = tempfile::tempdir().expect("temp");
        let store = FileNewProjectDefaultsStore::new(dir.path());
        assert_eq!(store.load().await.expect("load"), NewProjectDefaults::default());
        let chosen = NewProjectDefaults { prepare_after_clone: true, create_repository: false };
        store.save(chosen).await.expect("save");
        assert_eq!(store.load().await.expect("load"), chosen);
        std::fs::write(dir.path().join(FILE), r#"{"prepare_after_clone":false}"#).expect("write");
        let one = store.load().await.expect("load");
        assert!(!one.prepare_after_clone && one.create_repository);
    }
}
