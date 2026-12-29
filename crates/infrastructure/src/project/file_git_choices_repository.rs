//! [`FileGitChoicesRepository`].

use std::path::{Path, PathBuf};

use application::project::ports::GitChoicesRepository;
use application::shared::ports::PortError;
use domain::{GitChoices, PROJECT_DIR, ProjectPath};
use serde::{Deserialize, Serialize};
use toml::Value;

use crate::shared::safe_project_path::{atomic_write, guard_persistence_file_path};

const PROJECT_TOML: &str = "project.toml";
const GENERAL: &str = "git.toml";

/// The `[git]` of `.code/project.toml`, that the team shares, or of a file of this computer.
pub struct FileGitChoicesRepository {
    config_dir: PathBuf,
}

/// The table as it is written.
#[derive(Debug, Default, Serialize, Deserialize)]
struct StoredGit {
    #[serde(skip_serializing_if = "Option::is_none")]
    default_remote: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_base_branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    branch_prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    branch_naming: Option<String>,
}

fn invalid(error: impl std::fmt::Display) -> PortError {
    PortError::unreadable("project.invalid_config", error)
}

/// Cards had types, and the name of a branch could tell it.
fn without_type(name: &str) -> String {
    ["{type}/", "{type}-", "{type}"].iter().fold(name.to_owned(), |name, own| name.replace(own, ""))
}

impl FileGitChoicesRepository {
    /// Keeps the general choices in the configuration folder.
    #[must_use]
    pub const fn new(config_dir: PathBuf) -> Self {
        Self { config_dir }
    }

    fn path(&self, project: Option<&ProjectPath>) -> PathBuf {
        project.map_or_else(
            || self.config_dir.join(GENERAL),
            |own| Path::new(own.as_str()).join(PROJECT_DIR).join(PROJECT_TOML),
        )
    }

    /// The whole file. None when there is no file.
    async fn document(path: &Path) -> Result<Option<toml::Table>, PortError> {
        guard_persistence_file_path(path, "git choices")?;
        match tokio::fs::read_to_string(path).await {
            Ok(text) => toml::from_str(&text).map(Some).map_err(invalid),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(PortError::Io(format!("read {}: {e}", path.display()))),
        }
    }
}

#[async_trait::async_trait]
impl GitChoicesRepository for FileGitChoicesRepository {
    async fn load(&self, project: Option<&ProjectPath>) -> Result<GitChoices, PortError> {
        let document = Self::document(&self.path(project)).await?.unwrap_or_default();
        let Some(git) = document.get("git") else { return Ok(GitChoices::default()) };
        let own: StoredGit = git.clone().try_into().map_err(invalid)?;
        Ok(GitChoices {
            remote: own.default_remote,
            base_branch: own.default_base_branch,
            branch_prefix: own.branch_prefix,
            branch_naming: own.branch_naming.map(|name| without_type(&name)),
        })
    }

    async fn save(
        &self,
        project: Option<&ProjectPath>,
        choices: &GitChoices,
    ) -> Result<(), PortError> {
        let path = self.path(project);
        let document = Self::document(&path).await?;
        if document.is_none() && project.is_some() {
            return Err(PortError::Refused {
                code: "project.not_prepared",
                subject: String::new(),
            });
        }
        let mut document = document.unwrap_or_default();
        let own = StoredGit {
            default_remote: choices.remote.clone(),
            default_base_branch: choices.base_branch.clone(),
            branch_prefix: choices.branch_prefix.clone(),
            branch_naming: choices.branch_naming.clone(),
        };
        let own = Value::try_from(own).map_err(invalid)?;
        if own.as_table().is_some_and(toml::Table::is_empty) {
            document.remove("git");
        } else {
            document.insert("git".to_owned(), own);
        }
        let text = toml::to_string_pretty(&document).map_err(invalid)?;
        atomic_write(&path, text.as_bytes()).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_rest_of_the_project_file_stays_as_it_is() {
        let dir = tempfile::tempdir().expect("temp");
        let root = ProjectPath::new(dir.path().display().to_string()).expect("path");
        let repository = FileGitChoicesRepository::new(dir.path().join("config"));
        let choices =
            GitChoices { base_branch: Some("release".to_owned()), ..GitChoices::default() };
        let refused = repository.save(Some(&root), &choices).await.expect_err("not prepared");
        assert!(matches!(refused, PortError::Refused { code: "project.not_prepared", .. }));

        let file = dir.path().join(PROJECT_DIR).join(PROJECT_TOML);
        std::fs::create_dir_all(file.parent().expect("parent")).expect("folder");
        std::fs::write(&file, "version = 3\nproject_id = \"demo\"\n").expect("write");
        repository.save(Some(&root), &choices).await.expect("save");
        assert_eq!(repository.load(Some(&root)).await.expect("load"), choices);
        assert_eq!(repository.load(None).await.expect("general"), GitChoices::default());
        repository.save(Some(&root), &GitChoices::default()).await.expect("clear");
        let text = std::fs::read_to_string(&file).expect("read");
        assert!(text.contains("project_id = \"demo\"") && !text.contains("git"), "{text}");
        repository.save(None, &choices).await.expect("general");
        assert_eq!(repository.load(None).await.expect("general"), choices);
    }

    #[tokio::test]
    async fn what_told_the_type_of_a_card_is_left_out() {
        let dir = tempfile::tempdir().expect("temp");
        let text = "[git]\nbranch_naming = \"{type}/{card_id}-{slug}\"\n\
            [git.card_base_branches]\nhotfix = \"main\"\n";
        std::fs::write(dir.path().join(GENERAL), text).expect("write");
        let choices = FileGitChoicesRepository::new(dir.path().to_path_buf()).load(None).await;
        assert_eq!(choices.expect("load").branch_naming.as_deref(), Some("{card_id}-{slug}"));
    }
}
