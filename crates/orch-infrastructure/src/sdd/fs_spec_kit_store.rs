//! File-backed [`SpecKitStore`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::project::ports::ProjectRepository;
use orch_application::sdd::ports::SpecKitStore;
use orch_application::shared::ports::PortError;
use orch_domain::{Card, ProjectId, SpecArtifactEntry, SpecArtifactPath};

use crate::shared::safe_project_path::{create_parent_dirs, resolve_safe_relative_path};

const ORCH_DIR: &str = ".orch-v3";
const ORCH_CONSTITUTION: &str = "constitution.md";
const SPEC_KIT_CONSTITUTION: &str = ".specify/memory/constitution.md";

/// Lists and reads spec-kit artifacts for a card.
pub struct FsSpecKitStore {
    projects: Arc<dyn ProjectRepository>,
}

impl FsSpecKitStore {
    /// Constructs the adapter.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    async fn project_root(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(PathBuf::from(project.path().as_str()))
    }

    async fn run_blocking<T, F>(f: F) -> Result<T, PortError>
    where
        T: Send + 'static,
        F: FnOnce() -> Result<T, PortError> + Send + 'static,
    {
        tokio::task::spawn_blocking(f)
            .await
            .map_err(|e| PortError::Io(format!("spawn_blocking: {e}")))?
    }

    fn spec_root_relative(root: &Path, card: &Card) -> Result<String, PortError> {
        let kit_relative = format!("specs/{}", card.id().as_str());
        let kit_path = resolve_safe_relative_path(root, &kit_relative)?;
        if kit_path.is_dir() {
            return Ok(kit_relative);
        }
        Ok(card.spec_dir().to_owned())
    }

    fn join_spec(
        root: &Path,
        spec_root: &str,
        path: &SpecArtifactPath,
    ) -> Result<PathBuf, PortError> {
        let joined = format!("{spec_root}/{}", path.as_str().trim_start_matches('/'));
        resolve_safe_relative_path(root, &joined)
    }

    async fn walk_dir(
        root: &Path,
        base: &Path,
        current: &Path,
        out: &mut Vec<SpecArtifactEntry>,
    ) -> Result<(), PortError> {
        let mut entries = tokio::fs::read_dir(current)
            .await
            .map_err(|e| PortError::Io(format!("read_dir {}: {e}", current.display())))?;
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|e| PortError::Io(format!("read_dir {}: {e}", current.display())))?
        {
            let path = entry.path();
            let meta = entry
                .metadata()
                .await
                .map_err(|e| PortError::Io(format!("stat {}: {e}", path.display())))?;
            if meta.is_dir() {
                Box::pin(Self::walk_dir(root, base, &path, out)).await?;
            } else if meta.is_file() {
                let relative = path
                    .strip_prefix(base)
                    .map_err(|_| PortError::Validation("path prefix mismatch".into()))?;
                let relative_str = relative.to_string_lossy().replace('\\', "/");
                out.push(SpecArtifactEntry::new(relative_str, meta.len()));
            }
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl SpecKitStore for FsSpecKitStore {
    async fn list_artifacts(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<Vec<SpecArtifactEntry>, PortError> {
        let root = self.project_root(project_id).await?;
        let card = card.clone();
        let root_for_walk = root.clone();
        let base = Self::run_blocking(move || {
            let spec_root = Self::spec_root_relative(&root, &card)?;
            let base = resolve_safe_relative_path(&root, &spec_root)?;
            if !base.is_dir() {
                return Err(PortError::NotFound("spec directory missing".into()));
            }
            Ok(base)
        })
        .await;
        let base = match base {
            Ok(path) => path,
            Err(PortError::NotFound(_)) => return Ok(Vec::new()),
            Err(err) => return Err(err),
        };
        let mut artifacts = Vec::new();
        Self::walk_dir(&root_for_walk, &base, &base, &mut artifacts).await?;
        artifacts.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        Ok(artifacts)
    }

    async fn read(
        &self,
        project_id: &ProjectId,
        card: &Card,
        path: &SpecArtifactPath,
    ) -> Result<String, PortError> {
        let root = self.project_root(project_id).await?;
        let card = card.clone();
        let path = path.clone();
        let file_path = Self::run_blocking(move || {
            let spec_root = Self::spec_root_relative(&root, &card)?;
            Self::join_spec(&root, &spec_root, &path)
        })
        .await?;
        let bytes = tokio::fs::read(&file_path).await.map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                PortError::NotFound(format!("artifact not found: {}", file_path.display()))
            } else {
                PortError::Io(format!("read {}: {e}", file_path.display()))
            }
        })?;
        String::from_utf8(bytes).map_err(|e| PortError::Validation(format!("utf-8: {e}")))
    }

    async fn write(
        &self,
        project_id: &ProjectId,
        card: &Card,
        path: &SpecArtifactPath,
        content: &str,
    ) -> Result<(), PortError> {
        let root = self.project_root(project_id).await?;
        let card = card.clone();
        let path = path.clone();
        let file_path = Self::run_blocking(move || {
            let spec_root = Self::spec_root_relative(&root, &card)?;
            let file_path = Self::join_spec(&root, &spec_root, &path)?;
            create_parent_dirs(&file_path)?;
            Ok(file_path)
        })
        .await?;
        tokio::fs::write(&file_path, content.as_bytes())
            .await
            .map_err(|e| PortError::Io(format!("write {}: {e}", file_path.display())))
    }

    async fn read_constitution(&self, project_id: &ProjectId) -> Result<Option<String>, PortError> {
        let root = self.project_root(project_id).await?;
        let orch_path = Self::run_blocking({
            let root = root.clone();
            move || resolve_safe_relative_path(&root, &format!("{ORCH_DIR}/{ORCH_CONSTITUTION}"))
        })
        .await?;
        if Self::run_blocking({
            let orch_path = orch_path.clone();
            move || Ok(orch_path.is_file())
        })
        .await?
        {
            let bytes = tokio::fs::read(&orch_path)
                .await
                .map_err(|e| PortError::Io(format!("read {}: {e}", orch_path.display())))?;
            let text = String::from_utf8(bytes)
                .map_err(|e| PortError::Validation(format!("utf-8: {e}")))?;
            return Ok(Some(text));
        }
        let kit_path = Self::run_blocking({
            let root = root.clone();
            move || resolve_safe_relative_path(&root, SPEC_KIT_CONSTITUTION)
        })
        .await?;
        if Self::run_blocking({
            let kit_path = kit_path.clone();
            move || Ok(kit_path.is_file())
        })
        .await?
        {
            let bytes = tokio::fs::read(&kit_path)
                .await
                .map_err(|e| PortError::Io(format!("read {}: {e}", kit_path.display())))?;
            let text = String::from_utf8(bytes)
                .map_err(|e| PortError::Validation(format!("utf-8: {e}")))?;
            return Ok(Some(text));
        }
        Ok(None)
    }
}
