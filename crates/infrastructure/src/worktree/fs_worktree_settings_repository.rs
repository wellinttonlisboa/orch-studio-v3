//! [`WorktreeSettingsRepository`] in `.code/project.toml`.

use std::path::Path;

use application::shared::ports::PortError;
use application::worktree::ports::WorktreeSettingsRepository;
use async_trait::async_trait;
use domain::{
    CopyOnWriteClone, PROJECT_DIR, ProjectPath, WorktreeOnCreate, WorktreeProjectSettings,
};
use toml::Value;

use crate::shared::safe_project_path::atomic_write;

const PROJECT_TOML: &str = "project.toml";

/// Reads and writes `[worktree]` of the project.
#[derive(Debug, Default, Clone, Copy)]
pub struct FsWorktreeSettingsRepository;

fn toml_path(project: &ProjectPath) -> std::path::PathBuf {
    Path::new(project.as_str()).join(PROJECT_DIR).join(PROJECT_TOML)
}

#[async_trait]
impl WorktreeSettingsRepository for FsWorktreeSettingsRepository {
    async fn load(&self, project: &ProjectPath) -> Result<WorktreeProjectSettings, PortError> {
        let path = toml_path(project);
        let Ok(text) = tokio::fs::read_to_string(&path).await else {
            return Ok(WorktreeProjectSettings::default());
        };
        let value: Value = match text.parse() {
            Ok(parsed) => parsed,
            Err(_) => {
                return Err(PortError::unreadable("project.invalid_config", "project.toml"));
            }
        };
        let table = value.get("worktree");
        let on_create = table.and_then(|own| own.get("on_create")).and_then(Value::as_bool);
        let copy_on_write = table.and_then(|own| own.get("copy_on_write")).and_then(Value::as_bool);
        Ok(WorktreeProjectSettings {
            on_create: WorktreeOnCreate::from_stored(on_create),
            copy_on_write: CopyOnWriteClone::from_stored(copy_on_write),
        })
    }

    async fn save(
        &self,
        project: &ProjectPath,
        settings: WorktreeProjectSettings,
    ) -> Result<(), PortError> {
        let path = toml_path(project);
        let mut value: Value = match tokio::fs::read_to_string(&path).await {
            Ok(text) => match text.parse() {
                Ok(parsed) => parsed,
                Err(_) => {
                    return Err(PortError::unreadable("project.invalid_config", "project.toml"));
                }
            },
            Err(_) => Value::Table(toml::map::Map::new()),
        };
        let table = value.as_table_mut().ok_or_else(|| {
            PortError::unreadable("project.invalid_config", "project.toml is not a table")
        })?;
        let mut worktree = toml::map::Map::new();
        worktree.insert("on_create".to_owned(), Value::Boolean(settings.on_create.is_on()));
        worktree.insert("copy_on_write".to_owned(), Value::Boolean(settings.copy_on_write.is_on()));
        table.insert("worktree".to_owned(), Value::Table(worktree));
        let encoded = toml::to_string_pretty(&value)
            .map_err(|e| PortError::Io(format!("encode project.toml: {e}")))?;
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Io(format!("mkdir {}: {e}", parent.display())))?;
        }
        atomic_write(&path, encoded.as_bytes()).await
    }
}

#[cfg(test)]
mod tests {
    use application::worktree::ports::WorktreeSettingsRepository;
    use domain::{CopyOnWriteClone, ProjectPath, WorktreeOnCreate, WorktreeProjectSettings};

    use super::FsWorktreeSettingsRepository;

    #[tokio::test]
    async fn missing_file_follows_the_defaults() {
        let dir = tempfile::tempdir().expect("temp");
        let path = ProjectPath::new(dir.path().to_string_lossy().into_owned()).expect("path");
        let settings = FsWorktreeSettingsRepository.load(&path).await.expect("load");
        assert!(settings.on_create.is_on());
        assert!(!settings.copy_on_write.is_on());
    }

    #[tokio::test]
    async fn writes_and_reads_the_worktree_table() {
        let dir = tempfile::tempdir().expect("temp");
        let path = ProjectPath::new(dir.path().to_string_lossy().into_owned()).expect("path");
        let wanted = WorktreeProjectSettings {
            on_create: WorktreeOnCreate::from_stored(Some(false)),
            copy_on_write: CopyOnWriteClone::from_stored(Some(true)),
        };
        FsWorktreeSettingsRepository.save(&path, wanted).await.expect("save");
        let settings = FsWorktreeSettingsRepository.load(&path).await.expect("load");
        assert_eq!(settings, wanted);
    }
}
