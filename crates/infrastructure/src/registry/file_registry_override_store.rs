//! [`FileRegistryOverrideStore`].

use std::path::PathBuf;
use std::sync::Arc;

use application::project::ports::ProjectRepository;
use application::registry::ports::RegistryOverrideStore;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{ItemKind, ItemOrigin, ItemSlug, ItemVersion, ProjectId, RegistryItem};

use super::content_digest::content_digest;
use super::parse_frontmatter::parse_frontmatter;
use crate::shared::safe_project_path::atomic_write;

/// Overrides in `.code/registry/overrides/<kind>/<slug>.md`.
pub struct FileRegistryOverrideStore {
    projects: Arc<dyn ProjectRepository>,
}

impl FileRegistryOverrideStore {
    /// Store of `projects`.
    #[must_use]
    pub const fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    async fn root_of(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", project_id.as_str()))?;
        Ok(std::path::Path::new(project.path().as_str())
            .join(".code")
            .join("registry")
            .join("overrides"))
    }
}

fn render(item: &RegistryItem) -> String {
    let mut text = format!(
        "---\nslug: {}\nversion: {}\ndescription: {}\n",
        item.slug().as_str(),
        item.version().as_str(),
        item.description()
    );
    if let Some(command) = item.executable() {
        use std::fmt::Write;
        let _ = writeln!(text, "command: {command}");
    }
    text.push_str("---\n");
    text.push_str(item.body());
    text
}

#[async_trait]
impl RegistryOverrideStore for FileRegistryOverrideStore {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<RegistryItem>, PortError> {
        let root = self.root_of(project_id).await?;
        let mut items = Vec::new();
        for kind in ItemKind::all() {
            let folder = root.join(kind.folder());
            let Ok(mut dir) = tokio::fs::read_dir(&folder).await else {
                continue;
            };
            while let Some(entry) =
                dir.next_entry().await.map_err(|e| PortError::Io(format!("read overrides: {e}")))?
            {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let text = tokio::fs::read_to_string(&path)
                    .await
                    .map_err(|e| PortError::Io(format!("read override: {e}")))?;
                let parsed = parse_frontmatter(&text);
                let fallback = path.file_stem().and_then(|s| s.to_str()).unwrap_or("item");
                let slug = ItemSlug::new(parsed.slug.unwrap_or_else(|| fallback.to_owned()))
                    .map_err(PortError::rejected)?;
                let version =
                    ItemVersion::new(parsed.version.unwrap_or_else(|| "0.0.0".to_owned()))
                        .map_err(PortError::rejected)?;
                let mut item = RegistryItem::new(
                    kind,
                    slug,
                    version,
                    parsed.description.unwrap_or_default(),
                    parsed.body,
                    ItemOrigin::Project,
                );
                if let Some(command) = parsed.command {
                    item = item.with_executable(command.clone(), content_digest(&command));
                }
                items.push(item);
            }
        }
        Ok(items)
    }

    async fn save(&self, project_id: &ProjectId, item: &RegistryItem) -> Result<(), PortError> {
        let folder = self.root_of(project_id).await?.join(item.kind().folder());
        tokio::fs::create_dir_all(&folder)
            .await
            .map_err(|e| PortError::Io(format!("mkdir overrides: {e}")))?;
        let path = folder.join(format!("{}.md", item.slug().as_str()));
        atomic_write(&path, render(item).as_bytes()).await
    }

    async fn remove(
        &self,
        project_id: &ProjectId,
        kind: ItemKind,
        slug: &ItemSlug,
    ) -> Result<(), PortError> {
        let path = self
            .root_of(project_id)
            .await?
            .join(kind.folder())
            .join(format!("{}.md", slug.as_str()));
        match tokio::fs::remove_file(path).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(PortError::Io(format!("remove override: {error}"))),
        }
    }
}
