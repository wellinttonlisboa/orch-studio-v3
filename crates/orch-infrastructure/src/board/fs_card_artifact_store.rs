//! File-backed [`CardArtifactStore`].

use std::path::Path;
use std::sync::Arc;

use orch_application::board::ports::CardArtifactStore;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{Card, CardArtifactPresence, CardId, ProjectId};

use crate::shared::safe_project_path::{create_parent_dirs, resolve_safe_relative_path};

pub struct FsCardArtifactStore {
    projects: Arc<dyn ProjectRepository>,
}

impl FsCardArtifactStore {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    async fn project_root(&self, project_id: &ProjectId) -> Result<std::path::PathBuf, PortError> {
        let project =
            self.projects.find_by_id(project_id).await?.ok_or_else(|| {
                PortError::Repository("project not found for artifacts".to_owned())
            })?;
        Ok(Path::new(project.path().as_str()).to_path_buf())
    }

    fn join_spec(
        root: &Path,
        card: &Card,
        relative: &str,
    ) -> Result<std::path::PathBuf, PortError> {
        let joined = format!("{}/{}", card.spec_dir(), relative.trim_start_matches('/'));
        resolve_safe_relative_path(root, &joined)
    }

    async fn file_nonempty(path: &Path) -> Result<bool, PortError> {
        if !path.exists() {
            return Ok(false);
        }
        let meta = tokio::fs::metadata(path)
            .await
            .map_err(|e| PortError::Io(format!("stat {}: {e}", path.display())))?;
        Ok(meta.is_file() && meta.len() > 0)
    }
}

#[async_trait::async_trait]
impl CardArtifactStore for FsCardArtifactStore {
    async fn presence(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<CardArtifactPresence, PortError> {
        let root = self.project_root(project_id).await?;
        let spec = Self::join_spec(&root, card, "spec.md")?;
        let plan = Self::join_spec(&root, card, "plan.md")?;
        let tasks = Self::join_spec(&root, card, "tasks.md")?;
        let review = Self::join_spec(&root, card, "review.md")?;
        let prompts_dir = {
            let path = Self::join_spec(&root, card, "prompts")?;
            if path.is_dir() {
                let mut entries = tokio::fs::read_dir(&path)
                    .await
                    .map_err(|e| PortError::Io(format!("read_dir {}: {e}", path.display())))?;
                let mut any = false;
                while let Some(entry) = entries
                    .next_entry()
                    .await
                    .map_err(|e| PortError::Io(format!("read_dir {}: {e}", path.display())))?
                {
                    if matches!(entry.file_type().await, Ok(meta) if meta.is_file()) {
                        any = true;
                        break;
                    }
                }
                any
            } else {
                false
            }
        };
        let release = Self::join_spec(&root, card, "release.md")?;
        Ok(CardArtifactPresence {
            spec_md: Self::file_nonempty(&spec).await?,
            plan_md: Self::file_nonempty(&plan).await?,
            tasks_md: Self::file_nonempty(&tasks).await?,
            prompts_dir,
            review_md: Self::file_nonempty(&review).await?,
            release_md: Self::file_nonempty(&release).await?,
            homolog_release_ready: false,
        })
    }

    async fn read(
        &self,
        project_id: &ProjectId,
        card: &Card,
        relative_path: &str,
    ) -> Result<String, PortError> {
        let root = self.project_root(project_id).await?;
        let path = Self::join_spec(&root, card, relative_path)?;
        let bytes = match tokio::fs::read(&path).await {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(String::new()),
            Err(error) => {
                return Err(PortError::Io(format!("read {}: {error}", path.display())));
            }
        };
        String::from_utf8(bytes).map_err(|e| PortError::Validation(format!("utf-8: {e}")))
    }

    async fn write(
        &self,
        project_id: &ProjectId,
        card: &Card,
        relative_path: &str,
        content: &str,
    ) -> Result<(), PortError> {
        let root = self.project_root(project_id).await?;
        let path = Self::join_spec(&root, card, relative_path)?;
        create_parent_dirs(&path)?;
        tokio::fs::write(&path, content.as_bytes())
            .await
            .map_err(|e| PortError::Io(format!("write {}: {e}", path.display())))
    }

    async fn list_prompts(
        &self,
        project_id: &ProjectId,
        _card_id: &CardId,
        spec_dir: &str,
    ) -> Result<Vec<String>, PortError> {
        let root = self.project_root(project_id).await?;
        let path = resolve_safe_relative_path(&root, &format!("{spec_dir}/prompts"))?;
        if !path.is_dir() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        let mut entries = tokio::fs::read_dir(&path)
            .await
            .map_err(|e| PortError::Io(format!("read_dir {}: {e}", path.display())))?;
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|e| PortError::Io(format!("read_dir {}: {e}", path.display())))?
        {
            if matches!(entry.file_type().await, Ok(meta) if meta.is_file()) {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        names.sort();
        Ok(names)
    }
}

#[cfg(test)]
mod tests {
    use orch_domain::{
        Card, CardId, CardSize, CardType, CreateCardParams, DisplayName, Project, ProjectId,
        ProjectPath,
    };

    use super::*;
    use crate::project::persistence::FileProjectRepository;

    #[tokio::test]
    async fn rejects_path_traversal_outside_spec_dir() {
        let dir = tempfile::tempdir().expect("temp");
        let config = dir.path().join("cfg");
        let repo = Arc::new(FileProjectRepository::with_config_dir(config));
        let project = Project::with_default_catalog(
            ProjectId::new("p1").expect("id"),
            DisplayName::new("P").expect("name"),
            ProjectPath::new(dir.path().join("ws").to_string_lossy().into_owned()).expect("path"),
        )
        .expect("project");
        repo.save(&project).await.expect("save");
        let card = Card::create(CreateCardParams {
            id: CardId::new("c1").expect("id"),
            title: "T".to_owned(),
            description: None,
            card_type: CardType::Feature,
            card_size: CardSize::Medium,
            sprint_id: None,
            owner_handle: None,
        })
        .expect("card");
        let store = FsCardArtifactStore::new(repo);
        let err = store
            .read(&project.id().clone(), &card, "../secrets.txt")
            .await
            .expect_err("traversal");
        assert!(matches!(err, PortError::Validation(_)));
    }
}
